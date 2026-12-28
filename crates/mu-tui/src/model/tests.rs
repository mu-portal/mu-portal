//! The tests of the rules that the sub-models hold, with random orders of messages.

use mu_config::Kind;
use mu_model::{NamedWorld, Setup, WorldId};
use proptest::prelude::*;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers, MouseEvent, MouseEventKind};

use super::Model;
use super::late_replies::{LateReplies, Taken};
use crate::probe::PENDING_MAX;
use crate::registry::EntryId;
use crate::update::{Msg, update};

fn run(entry: &str) -> Msg {
    Msg::Run {
        entry: EntryId::of(entry),
        arg: None,
    }
}

fn text_key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), Modifiers::NONE)
}

#[test]
fn a_graphics_answer_takes_256_keys() {
    let mut late = LateReplies::default();
    late.wait();
    let start = KeyEvent::new(KeyCode::Char('_'), Modifiers::ALT);
    assert_eq!(late.take(start), Taken::Part);
    let text: Vec<Taken> = std::iter::once('G')
        .chain(std::iter::repeat_n('x', 255))
        .map(|c| late.take(text_key(c)))
        .collect();
    assert_eq!(text, vec![Taken::Part; 256]);
    assert_eq!(late.take(text_key('y')), Taken::Part);
    let end = KeyEvent::new(KeyCode::Char('\\'), Modifiers::ALT);
    let body = format!("G{}", "x".repeat(255));
    assert_eq!(late.take(end), Taken::Graphics(body));
}

/// A key or a wheel step of the player.
fn input() -> impl Strategy<Value = Msg> {
    let code = prop_oneof![
        any::<char>().prop_map(KeyCode::Char),
        prop::char::range('a', 'z').prop_map(KeyCode::Char),
        prop::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::Tab,
            KeyCode::Up,
            KeyCode::PageUp,
            KeyCode::Function(1),
        ]),
    ];
    let modifiers = prop::sample::select(vec![
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::CONTROL,
        Modifiers::ALT,
    ]);
    let key = (code, modifiers)
        .prop_map(|(code, modifiers)| TermEvent::Key(KeyEvent::new(code, modifiers)));
    let wheel = prop::sample::select(vec![MouseEventKind::ScrollUp, MouseEventKind::ScrollDown])
        .prop_map(|kind| {
            TermEvent::Mouse(MouseEvent {
                kind,
                column: 0,
                row: 0,
                modifiers: Modifiers::NONE,
            })
        });
    prop_oneof![4 => key, 1 => wheel].prop_map(Msg::Terminal)
}

proptest! {
    #[test]
    fn no_press_stays_after_a_message(
        modal in prop::option::of(prop::sample::select(vec!["help-toggle", "commands-toggle", "completion-menu"])),
        inputs in prop::collection::vec(input(), 1..16),
    ) {
        let world = WorldId::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("an id");
        let (core, _port) = mu_model::core(Setup {
            worlds: Some(vec![NamedWorld::new(world, "game0/ann")]),
            ..Setup::new(Kind::Tui, String::new())
        });
        let mut model = Model::new(core);
        if let Some(entry) = modal {
            update(&mut model, run(entry));
        }
        for message in inputs {
            update(&mut model, message);
            prop_assert_eq!(model.keys.take_press(), None);
        }
    }

    #[test]
    fn the_held_bytes_stay_in_their_limit(
        length in prop_oneof![1..=PENDING_MAX, PENDING_MAX - 16..=PENDING_MAX],
        keys in prop::collection::vec(
            prop_oneof![8 => prop::char::range('0', '?'), 1 => any::<char>()],
            0..32,
        ),
    ) {
        let mut late = LateReplies::default();
        late.wait();
        let mut bytes = b"\x1b[".to_vec();
        bytes.resize(length.max(2), b'1');
        bytes.truncate(length);
        late.hold(bytes);
        prop_assert_eq!(late.held(), length);
        for c in keys {
            late.take(text_key(c));
            prop_assert!(late.held() <= PENDING_MAX, "{} bytes are held", late.held());
        }
    }
}
