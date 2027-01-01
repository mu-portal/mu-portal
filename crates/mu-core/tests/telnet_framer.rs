//! Tests of the telnet framer.

use std::collections::VecDeque;

use miniz_oxide::deflate::compress_to_vec_zlib;
use mu_core::telnet::{
    DO, DONT, EOR, GA, IAC, MAX_SUBNEGOTIATION, SB, SE, WILL, WONT, charset, escape, opt, ttype,
};
use mu_core::{Charset, Framer, Inbound, LineFramer, TelnetFramer, TelnetSettings, Tune};
use proptest::prelude::*;

use support::{reads, subnegotiation};

mod support;

/// The line bound of the framers.
const MAX_LINE: usize = mu_core::framer::MAX_LINE;

fn framer() -> TelnetFramer {
    TelnetFramer::new(TelnetSettings::default())
}

fn with_charset(charset: Charset) -> TelnetFramer {
    TelnetFramer::new(TelnetSettings {
        tune: Tune {
            charset,
            ..Tune::default()
        },
        ..TelnetSettings::default()
    })
}

fn with_window(columns: u16, rows: u16) -> TelnetFramer {
    TelnetFramer::new(TelnetSettings {
        tune: Tune {
            columns,
            rows,
            ..Tune::default()
        },
        ..TelnetSettings::default()
    })
}

/// What `framer` gives for each of `parts`, read in order.
fn feed_all(framer: &mut TelnetFramer, parts: &[&[u8]]) -> Vec<Inbound> {
    parts.iter().flat_map(|part| framer.feed(part)).collect()
}

fn line(text: &str) -> Inbound {
    Inbound::Line(text.to_owned())
}

fn prompt(text: &str) -> Inbound {
    Inbound::Prompt(text.to_owned())
}

fn lines(items: Vec<Inbound>) -> Vec<String> {
    items
        .into_iter()
        .filter_map(|item| match item {
            Inbound::Line(text) => Some(text),
            _ => None,
        })
        .collect()
}

/// The reply of `framer` to `bytes`, after the parts before it.
fn reply_to(framer: &mut TelnetFramer, bytes: &[u8]) -> Vec<u8> {
    framer
        .feed(bytes)
        .into_iter()
        .filter_map(|item| match item {
            Inbound::Reply(reply) => Some(reply),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn line_to_the_game() {
    assert_eq!(framer().encode("hi"), b"hi\r\n");
}

#[test]
fn line_ends() {
    assert_eq!(
        lines(framer().feed(b"one\r\ntwo\nthree\n")),
        ["one", "two", "three"]
    );
}

#[test]
fn cr_nul_across_reads() {
    assert_eq!(lines(feed_all(&mut framer(), &[b"a\r", b"\0b\n"])), ["ab"]);
}

#[test]
fn long_run_with_no_line_end() {
    let bytes = [vec![b'a'; MAX_LINE + 3], vec![b'\n']].concat();
    assert_eq!(
        lines(framer().feed(&bytes)),
        ["a".repeat(MAX_LINE), "aaa".to_owned()]
    );
}

#[test]
fn line_of_exactly_the_bound() {
    for end in [b"\n".as_slice(), b"\r\n"] {
        let bytes = [vec![b'a'; MAX_LINE], end.to_vec()].concat();
        assert_eq!(lines(framer().feed(&bytes)), ["a".repeat(MAX_LINE)]);
    }
}

#[test]
fn latin1_line_from_the_game() {
    assert_eq!(
        with_charset(Charset::Latin1).feed(b"caf\xe9\n"),
        [line("café")]
    );
}

#[test]
fn utf8_line_from_the_game() {
    assert_eq!(
        with_charset(Charset::Utf8).feed(b"caf\xc3\xa9\n\xe9\n"),
        [line("café"), line("\u{FFFD}")]
    );
}

#[test]
fn latin1_line_to_the_game() {
    let expected = [&b"caf\xe9 "[..], &[IAC, IAC], b" ?\r\n"].concat();
    assert_eq!(with_charset(Charset::Latin1).encode("café ÿ ✓"), expected);
}

#[test]
fn prompt_with_no_ga() {
    assert_eq!(framer().feed(b"Name: "), [prompt("Name: ")]);
}

#[test]
fn prompt_with_eor() {
    let bytes = [&b"HP 10> "[..], &[IAC, EOR]].concat();
    assert_eq!(framer().feed(&bytes), [prompt("HP 10> ")]);
}

#[test]
fn cr_or_nul_alone_gives_no_prompt() {
    let mut framer = framer();
    assert_eq!(framer.feed(b"Name: "), [prompt("Name: ")]);
    assert_eq!(framer.feed(b"\r"), []);
    assert_eq!(framer.feed(b"\0"), []);
}

#[test]
fn bare_cr_in_a_line_to_the_game() {
    assert_eq!(framer().encode("a\rb"), b"a\r\0b\r\n");
    assert_eq!(framer().encode("a\r"), b"a\r\0\r\n");
}

#[test]
fn prompt_with_ga() {
    let bytes = [&b"HP 10> "[..], &[IAC, GA], b"more"].concat();
    assert_eq!(framer().feed(&bytes), [prompt("HP 10> "), prompt("more")]);
}

#[test]
fn line_split_across_reads() {
    assert_eq!(
        feed_all(&mut framer(), &[b"hel", b"lo\n"]),
        [prompt("hel"), line("hello")]
    );
}

#[test]
fn read_that_ends_at_a_line_end() {
    let mut framer = framer();
    assert_eq!(framer.feed(b"hel"), [prompt("hel")]);
    assert_eq!(framer.feed(b"lo\n"), [line("hello")]);
}

#[test]
fn ga_after_a_line_end() {
    let bytes = [&b"ok\n"[..], &[IAC, GA]].concat();
    assert_eq!(framer().feed(&bytes), [line("ok")]);
}

#[test]
fn negotiation_alone() {
    let mut framer = framer();
    assert_eq!(framer.feed(b"Name: "), [prompt("Name: ")]);
    assert_eq!(
        framer.feed(&[IAC, WILL, opt::GMCP]),
        [Inbound::Reply(vec![IAC, DO, opt::GMCP])]
    );
}

#[test]
fn same_prompt_after_a_line() {
    assert_eq!(
        feed_all(&mut framer(), &[b"> ", b"ok\n> "]),
        [prompt("> "), line("> ok"), prompt("> ")]
    );
}

#[test]
fn two_marks_in_a_row() {
    let framer = framer();
    let mark = vec![IAC, DO, opt::TIMING_MARK];
    assert_eq!([framer.mark(), framer.mark()], [mark.clone(), mark]);
}

#[test]
fn answer_to_a_mark() {
    for verb in [WILL, WONT] {
        let bytes = [&b"one\n"[..], &[IAC, verb, opt::TIMING_MARK], b"two\n"].concat();
        assert_eq!(
            framer().feed(&bytes),
            [line("one"), Inbound::Mark, line("two")]
        );
    }
}

#[test]
fn gmcp_message() {
    let mut framer = framer();
    framer.feed(&[IAC, WILL, opt::GMCP]);
    assert_eq!(
        framer.feed(&subnegotiation(opt::GMCP, b"Logged.In")),
        [Inbound::Message {
            name: "GMCP".to_owned(),
            body: b"Logged.In".to_vec()
        }]
    );
}

#[test]
fn four_ttype_requests() {
    let mut framer = framer();
    framer.feed(&[IAC, DO, opt::TTYPE]);
    let request = subnegotiation(opt::TTYPE, &[ttype::SEND]);
    let answers: Vec<Vec<u8>> = (0..4).map(|_| reply_to(&mut framer, &request)).collect();
    let expected: Vec<Vec<u8>> = ["MU-PORTAL", "XTERM-256COLOR", "MTTS 269", "MTTS 269"]
        .iter()
        .map(|name| subnegotiation(opt::TTYPE, &[&[ttype::IS], name.as_bytes()].concat()))
        .collect();
    assert_eq!(answers, expected);
}

#[test]
fn ttype_request_while_ttype_is_off() {
    let request = subnegotiation(opt::TTYPE, &[ttype::SEND]);
    assert_eq!(reply_to(&mut framer(), &request), [] as [u8; 0]);
    let before_do = [&request[..], &[IAC, DO, opt::TTYPE]].concat();
    assert_eq!(reply_to(&mut framer(), &before_do), [IAC, WILL, opt::TTYPE]);
}

#[test]
fn ttype_answer_in_the_order_of_the_read() {
    let request = subnegotiation(opt::TTYPE, &[ttype::SEND]);
    let bytes = [
        &[IAC, DO, opt::TTYPE][..],
        &request,
        &[IAC, DONT, opt::TTYPE],
    ]
    .concat();
    let expected = [
        &[IAC, WILL, opt::TTYPE][..],
        &subnegotiation(opt::TTYPE, &[&[ttype::IS][..], b"MU-PORTAL"].concat()),
        &[IAC, WONT, opt::TTYPE],
    ]
    .concat();
    for point in 0..=bytes.len() {
        let mut framer = framer();
        let replies = [
            reply_to(&mut framer, &bytes[..point]),
            reply_to(&mut framer, &bytes[point..]),
        ]
        .concat();
        assert_eq!(replies, expected, "split at {point}");
        assert!(
            reply_to(&mut framer, &request).is_empty(),
            "after DONT, split at {point}"
        );
    }
}

#[test]
fn naws_turns_on() {
    let expected = [
        &[IAC, WILL, opt::NAWS][..],
        &subnegotiation(opt::NAWS, &[0, 120, 0, 40]),
    ]
    .concat();
    assert_eq!(
        reply_to(&mut with_window(120, 40), &[IAC, DO, opt::NAWS]),
        expected
    );
}

#[test]
fn size_with_byte_255() {
    let expected = [
        &[IAC, WILL, opt::NAWS][..],
        &[IAC, SB, opt::NAWS, 0, IAC, IAC, 0, 40, IAC, SE],
    ]
    .concat();
    assert_eq!(
        reply_to(&mut with_window(u16::from(IAC), 40), &[IAC, DO, opt::NAWS]),
        expected
    );
}

/// The reply of a UTF-8 framer to a CHARSET request with `body` after the command.
fn charset_reply(body: &[u8]) -> Vec<u8> {
    let request = [&[charset::REQUEST][..], body].concat();
    reply_to(&mut framer(), &subnegotiation(opt::CHARSET, &request))
}

fn charset_answer(answer: &[u8]) -> Vec<u8> {
    subnegotiation(opt::CHARSET, answer)
}

#[test]
fn charset_is_offered() {
    assert_eq!(
        charset_reply(b";ISO-8859-1;utf-8"),
        charset_answer(&[&[charset::ACCEPTED][..], b"utf-8"].concat())
    );
}

#[test]
fn charset_request_with_ttable() {
    let body = [charset::TTABLE, &[1], b";UTF-8"].concat();
    assert_eq!(
        charset_reply(&body),
        charset_answer(&[&[charset::ACCEPTED][..], b"UTF-8"].concat())
    );
}

#[test]
fn charset_name_that_is_not_utf8_is_skipped() {
    assert_eq!(
        charset_reply(b";\xc3\x28;UTF-8"),
        charset_answer(&[&[charset::ACCEPTED][..], b"UTF-8"].concat())
    );
}

#[test]
fn charset_is_not_offered() {
    assert_eq!(
        charset_reply(b";ISO-8859-1"),
        charset_answer(&[charset::REJECTED])
    );
}

/// A name that a CHARSET request offers and that is not UTF-8: a near name, or any bytes.
fn other_set() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        proptest::sample::select(
            &[
                "ISO-8859-1",
                "US-ASCII",
                "UTF-16",
                "UTF-8X",
                "XUTF-8",
                "UTF8"
            ][..]
        )
        .prop_map(|name| name.as_bytes().to_vec()),
        proptest::collection::vec(any::<u8>(), 0..8),
    ]
}

proptest! {
    #[test]
    fn charset_utf_8_is_accepted_at_each_place_with_each_separator(
        name in "[Uu][Tt][Ff]-8",
        separator in any::<u8>().prop_filter("a byte of the name", |byte| {
            !b"utf-8".contains(&byte.to_ascii_lowercase())
        }),
        mut others in proptest::collection::vec(other_set(), 0..6),
        place in any::<proptest::sample::Index>(),
    ) {
        for other in &mut others {
            other.retain(|byte| *byte != separator);
        }
        prop_assume!(others.iter().all(|other| !other.eq_ignore_ascii_case(b"UTF-8")));
        others.insert(place.index(others.len() + 1), name.clone().into_bytes());
        let body = [&[separator][..], &others.join(&separator)].concat();
        prop_assert_eq!(
            charset_reply(&body),
            charset_answer(&[&[charset::ACCEPTED][..], name.as_bytes()].concat())
        );
    }
}

/// The CHARSET requests of the `TinyMUX` family, as each server sends them. `PennMUSH` puts the
/// codeset of its locale after UTF-8, here the name of the C locale. `RhostMUSH` uses a space as
/// its separator and names one set.
#[test]
fn charset_request_of_each_family() {
    for (family, body) in [
        (
            "tinymux",
            &b";UTF-8;ISO-8859-1;ISO-8859-2;US-ASCII;CP437"[..],
        ),
        (
            "pennmush",
            b";UTF-8;ANSI_X3.4-1968;US-ASCII;ASCII;x-penn-def",
        ),
        ("rhostmush", b" UTF-8"),
    ] {
        assert_eq!(
            charset_reply(body),
            charset_answer(&[&[charset::ACCEPTED][..], b"UTF-8"].concat()),
            "{family}"
        );
    }
}

#[test]
fn ttable_prefix_with_no_version() {
    assert_eq!(
        charset_reply(charset::TTABLE),
        charset_answer(&[charset::REJECTED])
    );
}

#[test]
fn empty_charset_list() {
    for body in [Vec::new(), [charset::TTABLE, &[1]].concat()] {
        assert_eq!(
            charset_reply(&body),
            charset_answer(&[charset::REJECTED]),
            "{body:?}"
        );
    }
}

fn telnet_message(item: &Inbound) -> Option<String> {
    match item {
        Inbound::Message { name, body } if name == "telnet" => {
            Some(String::from_utf8_lossy(body).into_owned())
        }
        _ => None,
    }
}

#[test]
fn subnegotiation_over_the_bound() {
    let mut framer = framer();
    framer.feed(&[IAC, WILL, opt::GMCP]);
    let items = framer.feed(&subnegotiation(
        opt::GMCP,
        &vec![b'a'; MAX_SUBNEGOTIATION + 1],
    ));
    let messages: Vec<String> = items.iter().filter_map(telnet_message).collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(
        messages[0].starts_with("subnegotiation-too-long "),
        "{messages:?}"
    );
    assert!(messages[0].contains(&opt::GMCP.to_string()), "{messages:?}");
    assert!(
        !items
            .iter()
            .any(|item| matches!(item, Inbound::Message { name, .. } if name == "GMCP"))
    );
}

#[test]
fn bad_compressed_stream() {
    let mut framer = framer();
    framer.feed(&[IAC, WILL, opt::MCCP2]);
    let first = [&subnegotiation(opt::MCCP2, &[])[..], &[0x00, 0x01, 0x02]].concat();
    let items = feed_all(&mut framer, &[&first, b"more\n"]);
    let messages: Vec<String> = items.iter().filter_map(telnet_message).collect();
    assert_eq!(messages.len(), 1, "{items:?}");
    assert!(
        messages[0].starts_with("bad-compressed-stream "),
        "{messages:?}"
    );
    assert!(
        !items
            .iter()
            .any(|item| matches!(item, Inbound::Line(_) | Inbound::Prompt(_)))
    );
}

#[test]
fn compressed_lines() {
    let mut framer = framer();
    framer.feed(&[IAC, WILL, opt::MCCP2]);
    let bytes = [
        &subnegotiation(opt::MCCP2, &[])[..],
        &compress_to_vec_zlib(b"one\ntwo\n", 6),
    ]
    .concat();
    assert_eq!(lines(framer.feed(&bytes)), ["one", "two"]);
}

#[test]
fn latin1_round_trip() {
    for code in (0..256_u16).map(|code| u8::try_from(code).unwrap()) {
        let character = char::from(code);
        if character == '\r' || character == '\n' {
            continue;
        }
        let bytes = with_charset(Charset::Latin1).encode(&character.to_string());
        assert_eq!(
            with_charset(Charset::Latin1).feed(&bytes),
            [Inbound::Line(character.to_string())],
            "{code}"
        );
    }
}

/// A byte of a random stream, with the line ends, CR NUL and GA favored.
fn stream_byte() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        4 => any::<u8>().prop_map(|byte| escape(&[byte])),
        2 => Just(b"\n".to_vec()),
        1 => Just(b"\r\0".to_vec()),
        1 => Just(b"\r\n".to_vec()),
        1 => Just(vec![IAC, GA]),
        1 => Just(vec![IAC, WILL, opt::TIMING_MARK]),
    ]
}

/// One part of a stream of the game: a negotiation command, a terminal type request that the
/// framer answers while TTYPE is on, a character set request or rejection, or text.
fn reply_part() -> impl Strategy<Value = Vec<u8>> {
    let option = prop_oneof![
        4 => prop::sample::select(vec![opt::TTYPE, opt::NAWS, opt::CHARSET]),
        2 => prop::sample::select(vec![opt::ECHO, opt::EOR, opt::GMCP, opt::TIMING_MARK]),
        1 => any::<u8>(),
    ];
    let charset_body = prop::sample::select(vec![
        [&[charset::REQUEST][..], b";UTF-8"].concat(),
        [&[charset::REQUEST][..], b";US-ASCII"].concat(),
        vec![charset::REJECTED],
    ]);
    prop_oneof![
        6 => (prop::sample::select(vec![WILL, WONT, DO, DONT]), option)
            .prop_map(|(verb, option)| vec![IAC, verb, option]),
        2 => Just(subnegotiation(opt::TTYPE, &[ttype::SEND])),
        2 => charset_body.prop_map(|body| subnegotiation(opt::CHARSET, &body)),
        1 => Just(b"ok\n> ".to_vec()),
    ]
}

proptest! {
    // The expected replies are those of one read for each part, so their order is the order of
    // the parts.
    #[test]
    fn telnet_framer_replies_keep_the_order_of_the_stream(
        parts in prop::collection::vec(reply_part(), 0..40),
        cuts in prop::collection::vec(any::<prop::sample::Index>(), 0..12),
    ) {
        let bytes = parts.concat();
        let points: Vec<usize> = cuts.iter().map(|cut| cut.index(bytes.len() + 1)).collect();
        let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        let expected = replies(feed_all(&mut framer(), &parts));
        prop_assert_eq!(&replies(framer().feed(&bytes)), &expected);
        prop_assert_eq!(replies(feed_all(&mut framer(), &reads(&bytes, &points))), expected);
    }

    #[test]
    fn telnet_framer_lines_ignore_read_splits(
        pieces in prop::collection::vec(stream_byte(), 0..200),
        cuts in prop::collection::vec(any::<prop::sample::Index>(), 0..12),
    ) {
        let bytes = pieces.concat();
        let points: Vec<usize> = cuts.iter().map(|cut| cut.index(bytes.len() + 1)).collect();
        let whole = lines(framer().feed(&bytes));
        prop_assert_eq!(lines(feed_all(&mut framer(), &reads(&bytes, &points))), whole);
    }

    #[test]
    fn framer_survives_any_payload(
        option in prop::sample::select(vec![opt::CHARSET, opt::TTYPE, opt::GMCP]),
        payload in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let mut framer = framer();
        framer.feed(&[IAC, DO, opt::TTYPE, IAC, WILL, opt::GMCP]);
        framer.feed(&subnegotiation(option, &payload));
        prop_assert_eq!(lines(framer.feed(b"ok\n")), vec!["ok".to_owned()]);
    }
}

/// The default tune with the character set `charset`.
fn tune(charset: Charset) -> Tune {
    Tune {
        charset,
        ..Tune::default()
    }
}

fn window(columns: u16, rows: u16) -> Tune {
    Tune {
        columns,
        rows,
        ..Tune::default()
    }
}

/// A CHARSET subnegotiation with `payload`.
fn charset_sb(payload: &[u8]) -> Vec<u8> {
    subnegotiation(opt::CHARSET, payload)
}

fn request(name: &str) -> Vec<u8> {
    charset_sb(&[&[charset::REQUEST, b';'], name.as_bytes()].concat())
}

/// A framer that sent `WILL CHARSET` and got `DO CHARSET`.
fn charset_on() -> TelnetFramer {
    let mut framer = framer();
    framer.feed(&[IAC, DO, opt::CHARSET]);
    framer
}

fn messages(items: &[Inbound]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            Inbound::Message { name, body } => {
                Some(format!("{name} {}", String::from_utf8_lossy(body)))
            }
            _ => None,
        })
        .collect()
}

fn replies(items: Vec<Inbound>) -> Vec<u8> {
    items
        .into_iter()
        .filter_map(|item| match item {
            Inbound::Reply(reply) => Some(reply),
            _ => None,
        })
        .flatten()
        .collect()
}

const REFUSED: &str = "telnet charset-refused the game refused the character set ISO-8859-1";

/// The message of a refused set that mu still uses.
fn refused_and_kept(set: &str) -> String {
    format!("telnet charset-refused the game refused the character set {set}, and mu still uses it")
}

/// The answer of a game that accepts `set`.
fn accepted(set: &str) -> Vec<u8> {
    charset_sb(&[&[charset::ACCEPTED], set.as_bytes()].concat())
}

#[test]
fn a_new_character_set_keeps_the_unfinished_line() {
    let mut framer = framer();
    framer.feed(b"caf");
    let _ = framer.retune(tune(Charset::Latin1));
    assert_eq!(framer.feed(b"\xe9\n"), [line("café")]);
}

#[test]
fn a_new_window_size() {
    let mut framer = framer();
    framer.feed(&[IAC, DO, opt::NAWS]);
    assert_eq!(
        framer.retune(window(100, 40)),
        subnegotiation(opt::NAWS, &[0, 100, 0, 40])
    );
}

#[test]
fn the_same_tune_sends_nothing() {
    let mut framer = charset_on();
    framer.feed(&[IAC, DO, opt::NAWS]);
    assert_eq!(framer.retune(Tune::default()), Vec::<u8>::new());
}

#[test]
fn a_new_window_size_with_naws_off() {
    let mut framer = framer();
    assert_eq!(framer.retune(window(100, 40)), Vec::<u8>::new());
    let reply = reply_to(&mut framer, &[IAC, DO, opt::NAWS]);
    let size = subnegotiation(opt::NAWS, &[0, 100, 0, 40]);
    assert!(reply.ends_with(&size), "{reply:?}");
}

#[test]
fn a_new_character_set_asks_the_game() {
    assert_eq!(
        charset_on().retune(tune(Charset::Latin1)),
        request("ISO-8859-1")
    );
}

#[test]
fn no_request_with_charset_off_on_the_client_side() {
    let mut framer = framer();
    framer.feed(&[IAC, WILL, opt::CHARSET]);
    assert_eq!(framer.retune(tune(Charset::Latin1)), Vec::<u8>::new());
    assert_eq!(framer.encode("é"), b"\xe9\r\n");
}

#[test]
fn a_rejection_keeps_the_set_and_gives_a_message() {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    let out = framer.feed(&charset_sb(&[charset::REJECTED]));
    assert_eq!(messages(&out), [refused_and_kept("ISO-8859-1")]);
    assert_eq!(framer.encode("é"), b"\xe9\r\n");
}

#[test]
fn a_change_while_a_request_is_open() {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    assert_eq!(framer.retune(tune(Charset::Utf8)), Vec::<u8>::new());
    let out = framer.feed(&accepted("ISO-8859-1"));
    assert_eq!(replies(out), request("UTF-8"));
}

#[test]
fn a_rejection_while_a_newer_set_waits() {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    let _ = framer.retune(tune(Charset::Utf8));
    let out = framer.feed(&charset_sb(&[charset::REJECTED]));
    assert_eq!(messages(&out), [REFUSED]);
    assert_eq!(replies(out), request("UTF-8"));
}

#[test]
fn both_sides_ask() {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    let reply = reply_to(&mut framer, &request("ISO-8859-1"));
    assert_eq!(reply, accepted("ISO-8859-1"));
    let out = framer.feed(&charset_sb(&[charset::REJECTED]));
    assert_eq!(out, []);
}

#[test]
fn an_accepted_game_request_closes_the_request_of_the_client() {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    reply_to(&mut framer, &request("ISO-8859-1"));
    assert_eq!(framer.retune(tune(Charset::Utf8)), request("UTF-8"));
    // The game rejects the request that crossed its own, and then the new one.
    assert_eq!(framer.feed(&charset_sb(&[charset::REJECTED])), []);
    assert_eq!(
        messages(&framer.feed(&charset_sb(&[charset::REJECTED]))),
        [refused_and_kept("UTF-8")]
    );
}

/// A framer whose request for `ISO-8859-1` crossed one of the game, and whose request for
/// `UTF-8` is open.
fn with_a_crossed_request() -> TelnetFramer {
    let mut framer = charset_on();
    let _ = framer.retune(tune(Charset::Latin1));
    reply_to(&mut framer, &request("ISO-8859-1"));
    assert_eq!(framer.retune(tune(Charset::Utf8)), request("UTF-8"));
    framer
}

#[test]
fn a_game_that_accepts_a_crossed_request_can_still_refuse_the_next_one() {
    let mut framer = with_a_crossed_request();
    assert_eq!(framer.feed(&accepted("ISO-8859-1")), []);
    let out = framer.feed(&charset_sb(&[charset::REJECTED]));
    assert_eq!(messages(&out), [refused_and_kept("UTF-8")]);
}

#[test]
fn two_crossed_requests_keep_the_refusal_of_the_third_one() {
    let mut framer = with_a_crossed_request();
    reply_to(&mut framer, &request("UTF-8"));
    assert_eq!(framer.retune(tune(Charset::Latin1)), request("ISO-8859-1"));
    assert_eq!(framer.feed(&accepted("ISO-8859-1")), []);
    assert_eq!(framer.feed(&accepted("UTF-8")), []);
    let out = framer.feed(&charset_sb(&[charset::REJECTED]));
    assert_eq!(messages(&out), [refused_and_kept("ISO-8859-1")]);
}

#[test]
fn a_game_that_skips_a_crossed_request_can_accept_the_next_one() {
    let mut framer = with_a_crossed_request();
    assert_eq!(framer.feed(&accepted("UTF-8")), []);
    assert_eq!(framer.retune(tune(Charset::Latin1)), request("ISO-8859-1"));
}

/// One step between the client and the game in a CHARSET exchange.
#[derive(Clone, Debug)]
enum Exchange {
    Retune(Charset),
    Accepted(Charset),
    Rejected,
    GameRequest(Charset),
}

fn any_charset() -> impl Strategy<Value = Charset> {
    prop_oneof![Just(Charset::Utf8), Just(Charset::Latin1)]
}

fn exchange() -> impl Strategy<Value = Exchange> {
    prop_oneof![
        any_charset().prop_map(Exchange::Retune),
        any_charset().prop_map(Exchange::Accepted),
        Just(Exchange::Rejected),
        any_charset().prop_map(Exchange::GameRequest),
    ]
}

proptest! {
    #[test]
    fn at_most_one_request_is_open(steps in prop::collection::vec(exchange(), 0..32)) {
        let mut framer = charset_on();
        let header = [IAC, SB, opt::CHARSET, charset::REQUEST];
        let mut open = None;
        // The set of each request that an accepted game request closed, and that has no answer yet.
        let mut crossed: VecDeque<Charset> = VecDeque::new();
        let mut set = Charset::Utf8;
        for step in steps {
            let sent = match step {
                Exchange::Retune(next) => {
                    set = next;
                    framer.retune(tune(next))
                }
                Exchange::Accepted(named) => {
                    if crossed.is_empty() || (open == Some(named) && !crossed.contains(&named)) {
                        open = None;
                        crossed.clear();
                    } else {
                        crossed.pop_front();
                    }
                    replies(framer.feed(&accepted(named.name())))
                }
                Exchange::Rejected => {
                    if crossed.pop_front().is_none() {
                        open = None;
                    }
                    replies(framer.feed(&charset_sb(&[charset::REJECTED])))
                }
                Exchange::GameRequest(offered) => {
                    if offered == set && let Some(asked) = open.take() {
                        crossed.push_back(asked);
                    }
                    replies(framer.feed(&request(offered.name())))
                }
            };
            if sent.windows(header.len()).any(|window| window == header) {
                prop_assert!(open.is_none(), "a second request while one is open");
                prop_assert_eq!(&sent[sent.len() - request(set.name()).len()..], request(set.name()));
                open = Some(set);
            }
        }
    }

    #[test]
    fn a_retune_keeps_the_unfinished_line(
        text in "[a-z]{1,32}",
        split in any::<prop::sample::Index>(),
        next in any_charset(),
    ) {
        let framers: [Box<dyn Framer>; 2] = [Box::new(framer()), Box::new(LineFramer::new())];
        for mut framer in framers {
            let at = split.index(text.len());
            framer.feed(&text.as_bytes()[..at]);
            let _ = framer.retune(tune(next));
            let rest = [&text.as_bytes()[at..], b"\n"].concat();
            prop_assert_eq!(lines(framer.feed(&rest)), [text.clone()]);
        }
    }
}
