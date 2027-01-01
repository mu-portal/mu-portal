//! What a send key of a bound editor gives the server.

mod support;

use mu_client::Send;
use mu_model::{Command, Effect, Held, Input, SendMode, Sent, TabFront, persons_key};
use support::{ARIA, BRYN, Rig, block, id, listed, send_of};

const LINES: &[&str] = &[
    "output",
    "editor below main",
    "output as pages right of main",
    "editor as reply below pages",
];

/// The plan of [`LINES`] that binds `reply` to `to`.
fn plan(to: &str) -> mu_proto::Plan {
    let mut plan = support::grouped(LINES, &[("pages", &["pages"], &[], "player")]);
    let table = mu_proto::EditorTable {
        to: to.to_owned(),
        ..Default::default()
    };
    plan.editors.insert("reply".to_owned(), table);
    plan
}

/// A core that binds `reply` to `pages`, whose worlds have the page form `form`. The game of
/// `alpha/aria` sent a page of Bob and one of Joe, and the tab `all` is in front.
fn with_form(form: &str) -> Rig {
    let rig = Rig::with_plan(plan("pages"));
    let world = mu_proto::World {
        reply_form: form.to_owned(),
        ..listed(ARIA)
    };
    rig.port.feed(Input::Listed(Ok(vec![world])));
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.page(ARIA, "Joe pages: yo", &["pages"], &["Joe"]);
    rig.take();
    rig
}

fn bound() -> Rig {
    with_form("page {names}={text}")
}

/// [`bound`] with the tab `name` in front.
fn on(name: &str) -> Rig {
    let rig = bound();
    show(&rig, name);
    rig
}

fn show(rig: &Rig, name: &str) {
    let panes = rig.snapshot().panes;
    let pane = panes
        .iter()
        .find(|pane| pane.key.block == block("pages") && !pane.tabs.is_empty())
        .expect("the pane of the pages");
    let tab = pane
        .tabs
        .iter()
        .find(|tab| tab.name == name)
        .expect("a tab");
    rig.run(Command::TabFront(TabFront {
        block: block("pages"),
        tab: tab.id,
    }));
}

/// Presses a send key with `mode` in `reply` with `text`, and gives the texts that the server
/// then takes, one after the other.
fn press(rig: &Rig, text: &str, mode: SendMode) -> (Sent, Vec<String>) {
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    let sent = rig.core.send(seen, text.to_owned(), mode);
    let mut texts = Vec::new();
    while let Some(send) = send_of(&rig.take().0) {
        texts.push(send.text().to_owned());
        rig.accept(&send);
    }
    (sent, texts)
}

/// The texts of Enter with `text`, which the core takes.
fn enter(rig: &Rig, text: &str) -> Vec<String> {
    let (sent, texts) = press(rig, text, SendMode::Whole);
    assert_eq!(sent, Sent::Taken, "{:?}", rig.warnings());
    texts
}

/// The texts of Alt+Enter with `text`, which the core takes.
fn each_line(rig: &Rig, text: &str) -> Vec<String> {
    let (sent, texts) = press(rig, text, SendMode::EachLine);
    assert_eq!(sent, Sent::Taken, "{:?}", rig.warnings());
    texts
}

/// Enter with `text` sends nothing, keeps the text and gives one warning that holds `word`.
fn refuses(rig: &Rig, text: &str, word: &str) {
    assert_eq!(press(rig, text, SendMode::Whole), (Sent::Refused, vec![]));
    let warnings = rig.warnings();
    assert!(
        matches!(warnings.as_slice(), [warning] if warning.contains(word)),
        "{warnings:?}"
    );
}

#[test]
fn a_reply_to_one_person() {
    assert_eq!(
        enter(&on("Bob"), "yes, one moment"),
        ["page Bob=yes, one moment"]
    );
}

#[test]
fn a_pose() {
    assert_eq!(
        enter(&on("Joe"), ":jumps up and down"),
        ["page Joe=:jumps up and down"]
    );
}

#[test]
fn a_semipose() {
    assert_eq!(
        enter(&on("Bob"), ";'s hand raises"),
        ["page Bob=;'s hand raises"]
    );
}

#[test]
fn a_client_command() {
    let rig = on("Bob");
    assert_eq!(enter(&rig, "/pane-tab-prev pages"), Vec::<String>::new());
    assert_eq!(rig.warnings(), Vec::<String>::new());
}

#[test]
fn two_slashes() {
    assert_eq!(enter(&on("Bob"), "//me waves"), ["page Bob=/me waves"]);
}

#[test]
fn no_page_form() {
    let rig = with_form("");
    show(&rig, "Bob");
    refuses(&rig, "hi", ARIA);
}

#[test]
fn a_page_for_another_person() {
    assert_eq!(enter(&on("Joe"), "p bob=hi"), ["p bob=hi"]);
}

#[test]
fn an_equals_sign_on_the_second_line() {
    assert_eq!(
        enter(&on("Bob"), "page 3 is good\nx=1"),
        ["page Bob=page 3 is good\nx=1"]
    );
}

#[test]
fn a_page_command_on_all() {
    assert_eq!(enter(&bound(), "page bob=hi"), ["page bob=hi"]);
}

#[test]
fn a_page_for_each_line() {
    assert_eq!(
        each_line(&on("Bob"), "one\ntwo"),
        ["page Bob=one", "page Bob=two"]
    );
}

#[test]
fn a_blank_text() {
    assert_eq!(enter(&on("Bob"), " \n\n"), Vec::<String>::new());
}

#[test]
fn a_blank_line_between_two_pages() {
    assert_eq!(
        each_line(&on("Bob"), "one\n\ntwo"),
        ["page Bob=one", "page Bob=two"]
    );
}

#[test]
fn a_page_for_each_line_of_a_new_page() {
    assert_eq!(
        each_line(&bound(), "Jo=one\ntwo"),
        ["page Jo=one", "page Jo=two"]
    );
}

#[test]
fn a_page_command_of_two_lines() {
    assert_eq!(
        each_line(&on("Joe"), "p bob=one\ntwo"),
        ["p bob=one", "page bob=two"]
    );
}

#[test]
fn a_bound_send_needs_the_shown_tab() {
    let rig = on("Bob");
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    show(&rig, "Joe");
    rig.take();
    let sent = rig.core.send(seen, "yes".to_owned(), SendMode::Whole);
    assert_eq!(sent, Sent::Refused);
    assert_eq!(send_of(&rig.take().0), None);
    assert_eq!(
        rig.warnings(),
        ["the tab on the screen changed first, so this command sent nothing"]
    );
}

#[test]
fn a_command_after_another_tab_came_to_the_front() {
    let rig = on("Bob");
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    show(&rig, "Joe");
    let sent = rig
        .core
        .send(seen, "/layout-list".to_owned(), SendMode::Whole);
    assert_eq!(sent, Sent::Taken);
    for person in ["Bob", "Joe"] {
        let part = persons_key(&[person.to_owned()]);
        assert_eq!(
            rig.core.history(id(ARIA), Some(part)),
            Vec::<String>::new(),
            "{person}"
        );
    }
}

#[test]
fn a_tab_of_a_stream_in_a_shared_pane() {
    let shared = |group: &str| {
        let mut plan = support::grouped(LINES, &[("pages", &["pages"], &[], group)]);
        let pages = plan.outputs.get_mut("pages").expect("the table of pages");
        pages.worlds = vec!["*".to_owned()];
        plan
    };
    let mut of_aria = shared("player");
    of_aria.editors = plan("pages").editors;
    let rig = Rig::with_config(mu_proto::GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: of_aria.into(),
        world_layouts: vec![mu_proto::NamedLayout {
            key: BRYN.to_owned(),
            name: "theirs".to_owned(),
            plan: shared("stream").into(),
            ..Default::default()
        }],
        ..support::reply("1")
    });
    let worlds = [ARIA, BRYN].map(|world| mu_proto::World {
        reply_form: "page {names}={text}".to_owned(),
        ..listed(world)
    });
    rig.port.feed(Input::Listed(Ok(worlds.into())));
    rig.line_in(BRYN, "Ann pages: hi", &["pages"]);
    let panes = rig.snapshot().panes;
    let tabs = panes.iter().flat_map(|pane| &pane.tabs);
    let stream = tabs
        .into_iter()
        .find(|tab| tab.persons.is_none())
        .expect("the tab of the stream");
    show(&rig, &stream.name);
    rig.take();
    refuses(&rig, "Jo=hello", "no target");
}

#[test]
fn a_new_page() {
    let rig = bound();
    assert_eq!(
        enter(&rig, "Jo=meet at the inn"),
        ["page Jo=meet at the inn"]
    );
    let front = rig.snapshot().targets.remove(&block("reply"));
    assert_eq!(front, Some(mu_model::Target::All));
}

#[test]
fn a_new_page_to_two_persons() {
    // The input script of the type puts the names in the form of the game, on the server.
    let rig = Rig::with_plan(plan("pages"));
    let world = mu_proto::World {
        reply_form: "page {names}={text}".to_owned(),
        ..listed(ARIA)
    };
    rig.port.feed(Input::Listed(Ok(vec![world])));
    rig.take();
    assert_eq!(enter(&rig, "Jo Ann, Bob=hi"), ["page Jo Ann, Bob=hi"]);
    assert_eq!(id(ARIA), rig.snapshot().focus.expect("a world"));
}

#[test]
fn a_new_page_with_a_pose() {
    assert_eq!(
        enter(&bound(), "Joe=:jumps up and down"),
        ["page Joe=:jumps up and down"]
    );
}

#[test]
fn a_pose_with_no_name() {
    refuses(&bound(), ":smiles =)", "name=text");
}

#[test]
fn an_equals_sign_after_the_first_line() {
    refuses(&bound(), "Jo\nx=1", "name=text");
}

#[test]
fn no_name() {
    refuses(&bound(), "look", "name=text");
}

#[test]
fn enter_with_no_target() {
    let rig = Rig::with_plan(plan("none-placed"));
    rig.port.feed(Input::Listed(Ok(vec![listed(ARIA)])));
    rig.take();
    refuses(&rig, "secret", "no target");
}

#[test]
fn a_bound_editor_picks_the_pane() {
    let mut plan = support::grouped(
        &[
            "output",
            "editor below main",
            "output as pages right of main",
            "editor as reply below pages",
            "output as friends below reply",
        ],
        &[
            ("pages", &["pages"], &[], "player"),
            ("friends", &["pages"], &[], "player"),
        ],
    );
    let table = mu_proto::EditorTable {
        to: "pages".to_owned(),
        ..Default::default()
    };
    plan.editors.insert("reply".to_owned(), table);
    let rig = Rig::with_plan(plan);
    let world = mu_proto::World {
        reply_form: "page {names}={text}".to_owned(),
        ..listed(ARIA)
    };
    rig.port.feed(Input::Listed(Ok(vec![world])));
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    show(&rig, "Bob");
    rig.take();
    assert_eq!(enter(&rig, "/pane-tab-send hi"), ["page Bob=hi"]);
}

#[test]
fn a_send_that_names_no_editor() {
    let rig = on("Bob");
    let seen = rig.seen();
    assert_eq!(seen.editor, None);
    let sent = rig.core.send(seen, "secret".to_owned(), SendMode::Whole);
    assert_eq!(sent, Sent::Refused);
    assert!(send_of(&rig.take().0).is_none());
}

#[test]
fn the_binding_goes_before_a_send() {
    let rig = on("Bob");
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    rig.run(Command::EditorSet("reply to none".to_owned()));
    rig.take();
    let sent = rig.core.send(seen, "a secret".to_owned(), SendMode::Whole);
    assert_eq!(send_of(&rig.take().0), None);
    assert_eq!(sent, Sent::Refused);
}

/// Presses a send key with `mode` in `reply` with `text`, and gives the send that the server
/// has then.
fn first_send(rig: &Rig, text: &str, mode: SendMode) -> Send {
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    assert_eq!(rig.core.send(seen, text.to_owned(), mode), Sent::Taken);
    send_of(&rig.take().0).expect("a send")
}

/// The texts that come back to the editors of bound texts, when each editor held none.
fn returned(rig: &Rig) -> Vec<String> {
    let mut held = Vec::new();
    for each in rig.snapshot().returned {
        let bound = each.bound.into_iter().map(Some);
        for bound in std::iter::once(None).chain(bound) {
            let (world, text) = (each.world, String::new());
            held.push(Held { world, bound, text });
        }
    }
    let back = rig.core.take_returned(held).into_iter();
    back.map(|back| {
        assert_eq!(back.bound.map(|place| place.block), Some(block("reply")));
        back.text
    })
    .collect()
}

#[test]
fn a_new_page_lost_halfway() {
    let rig = bound();
    let one = first_send(&rig, "Jo=one\ntwo", SendMode::EachLine);
    assert_eq!(one.text(), "page Jo=one");
    rig.accept(&one);
    let two = send_of(&rig.take().0).expect("the second line");
    rig.refuse(&two, "the world is disconnected");
    assert_eq!(returned(&rig), ["Jo=two"]);
}

#[test]
fn a_returned_slash_stays_text() {
    let rig = on("Bob");
    let sent = first_send(&rig, "hi\n/look", SendMode::EachLine);
    rig.accept(&sent);
    let sent = send_of(&rig.take().0).expect("the second line");
    rig.refuse(&sent, "the world is disconnected");
    assert_eq!(returned(&rig), ["//look"]);
}

#[test]
fn a_refused_page_command() {
    let rig = on("Bob");
    let sent = first_send(&rig, "/pane-tab-send p al=hi", SendMode::Whole);
    assert_eq!(sent.text(), "page Bob=p al=hi");
    rig.refuse(&sent, "the world is disconnected");
    let back = returned(&rig);
    assert_eq!(back, ["/pane-tab-send p al=hi"]);
    assert_eq!(enter(&rig, &back[0]), ["page Bob=p al=hi"]);
}

#[test]
fn a_returned_page_command_with_a_line_after_it() {
    let rig = on("Bob");
    let one = first_send(&rig, "one\np Al=two\nthree", SendMode::EachLine);
    rig.accept(&one);
    let two = send_of(&rig.take().0).expect("the second line");
    assert_eq!(two.text(), "page Bob=p Al=two");
    rig.refuse(&two, "the world is disconnected");
    let back = returned(&rig);
    assert_eq!(back, ["/pane-tab-send p Al=two\nthree"]);
    assert_eq!(
        each_line(&rig, &back[0]),
        ["page Bob=p Al=two", "page Bob=three"]
    );
}

#[test]
fn two_slashes_keep_the_name_of_the_command() {
    let rig = on("Bob");
    assert_eq!(
        enter(&rig, "//pane-tab-send p Al=two"),
        ["page Bob=/pane-tab-send p Al=two"]
    );
}

#[test]
fn two_returned_pages_stay_apart() {
    let rig = on("Bob");
    let one = first_send(&rig, "one", SendMode::Whole);
    first_text_behind(&rig, "two");
    rig.refuse(&one, "the world is disconnected");
    assert_eq!(returned(&rig), ["one"]);
    let bob = persons_key(&["Bob".to_owned()]);
    assert_eq!(rig.core.history(id(ARIA), Some(bob)), ["one", "two"]);
}

#[test]
fn a_reply_leaves_two_records() {
    let rig = on("Bob");
    let sent = first_send(&rig, "yes", SendMode::Whole);
    assert_eq!(sent.text(), "page Bob=yes");
    let recorded = rig.take_recorded();
    let [Effect::RecordTyped { text, to, .. }] = &recorded[..] else {
        panic!("not one record: {recorded:?}");
    };
    assert_eq!((text.as_str(), to), ("yes", &Some(vec!["Bob".to_owned()])));
}

/// Presses Enter in `reply` with `text` while a send is with the server.
fn first_text_behind(rig: &Rig, text: &str) {
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    assert_eq!(
        rig.core.send(seen, text.to_owned(), SendMode::Whole),
        Sent::Taken
    );
}

#[test]
fn a_returned_page_command_keeps_its_names() {
    let rig = on("Bob");
    let one = first_send(&rig, "p Al=one\ntwo", SendMode::EachLine);
    rig.accept(&one);
    let two = send_of(&rig.take().0).expect("the second line");
    rig.refuse(&two, "the world is disconnected");
    assert_eq!(returned(&rig), ["p Al=two"]);
}
