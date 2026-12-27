//! The replies of the calls of the terminal client, the time of a notice, and the top row during
//! a paced send.

use std::sync::Arc;
use std::time::Duration;

use mu_client::Send;
use mu_model::{Call, SearchFrom};
use mu_proto::{Event, EventKind, QuoteValues, SearchLinesResponse, Source, World, WorldState};
use mu_tui::links::Links;
use mu_tui::screen::Restore;
use mu_tui::{Msg, draw_frame, take, view};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use support::{Client, Effect, Recorder, press, send_of, sends_of, start, taken, world_of};
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

mod support;

const LIMIT: Duration = Duration::from_secs(3);

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";

/// The top row of `app` on a screen of 80 by 24, with no space at its end.
fn top(app: &mut Client) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let row: String = (0..80).map(|x| buffer[(x, 0)].symbol()).collect();
    row.trim_end().to_owned()
}

/// The answer of the server to the call of a search `call`, from a journal of `alpha/aria`
/// that holds the lines `one` and `two` of the game.
fn answer(call: &Effect) -> SearchLinesResponse {
    let Effect::SearchLines { from, .. } = call else {
        panic!("no call of a search: {call:?}");
    };
    let line = |seq: u64, text: &str| Event {
        seq,
        world: ARIA.to_owned(),
        kind: EventKind::EVENT_KIND_LINE.into(),
        source: Source::SOURCE_GAME.into(),
        text: text.to_owned(),
        ..Default::default()
    };
    let events = match from {
        SearchFrom::Newest => vec![line(2, "two"), line(1, "one")],
        SearchFrom::Before(_) | SearchFrom::After(_) => Vec::new(),
    };
    SearchLinesResponse {
        journal_id: "j".to_owned(),
        events,
        ..Default::default()
    }
}

/// Presses `code` with `modifiers` in the search view, and answers each call of a search.
fn in_the_view(app: &mut Client, code: KeyCode, modifiers: Modifiers) {
    let mut calls = press(app, code, modifiers);
    while let Some(call) = calls.pop() {
        let found = support::Msg::Searched(Ok(Box::new(answer(&call))));
        calls.extend(support::update(app, found));
    }
}

/// The model of `worlds`, each connected. The first world is `alpha/aria`, which has a wait of
/// 500 ms between two texts of a quote. A quote of the lines `one` and `two` of the game goes
/// to it, through the search view. Gives the send of `one`, which the server did not answer
/// yet.
fn quoted(worlds: &[&str]) -> (Client, Send) {
    let mut app = support::clocked(Client::new(worlds.iter().map(ToString::to_string)));
    top(&mut app);
    let listed = worlds.iter().map(|name| World {
        state: WorldState::WORLD_STATE_CONNECTED.into(),
        quote: (*name == ARIA)
            .then(|| QuoteValues {
                wait_ms: 500,
                ..Default::default()
            })
            .into(),
        ..world_of(name)
    });
    support::update(&mut app, support::Msg::Listed(Ok(listed.collect())));
    in_the_view(&mut app, KeyCode::Char('f'), Modifiers::CONTROL);
    // A range from `two` up to `one`, then the review step.
    in_the_view(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    in_the_view(&mut app, KeyCode::Up, Modifiers::NONE);
    in_the_view(&mut app, KeyCode::Enter, Modifiers::ALT);
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(sends_of(&effects), [(ARIA, "one")]);
    let first = send_of(&effects);
    (app, first)
}

/// The server takes `send`, which is a text of the paced send with a text after it. Gives the
/// message of the end of the wait that the paced send then starts.
fn taken_with_a_wait(app: &mut Client, send: &Send) -> support::Msg {
    let effects = support::update(app, support::Msg::Reply(taken(send)));
    let [Effect::PacedWait { world, run, .. }] = effects.as_slice() else {
        panic!("no wait of the paced send: {effects:?}");
    };
    support::Msg::PacedWait {
        world: world.clone(),
        run: *run,
    }
}

/// The server takes `send`, and the wait of the paced send ends. Gives the send of the next
/// text.
fn next_text(app: &mut Client, send: &Send) -> Send {
    let waited = taken_with_a_wait(app, send);
    send_of(&support::update(app, waited))
}

#[test]
fn the_steps_of_a_quote_of_two_texts() {
    let (mut app, first) = quoted(&[ARIA]);
    let mut rows = vec![top(&mut app)];
    let waited = taken_with_a_wait(&mut app, &first);
    rows.push(top(&mut app));
    let second = send_of(&support::update(&mut app, waited));
    support::update(&mut app, support::Msg::Reply(taken(&second)));
    rows.push(top(&mut app));
    assert_eq!(
        rows,
        [
            "[alpha/aria] (sending 1/2)",
            "[alpha/aria] (sending 2/2)",
            "[alpha/aria]"
        ]
    );
}

#[test]
fn a_world_that_is_not_in_focus() {
    let (mut app, _) = quoted(&[ARIA, BRYN]);
    press(&mut app, KeyCode::Right, Modifiers::ALT);
    assert_eq!(top(&mut app), "alpha/aria (sending 1/2) [beta/bryn]");
}

#[test]
fn a_typed_line_behind_a_paced_send() {
    let (mut app, first) = quoted(&[ARIA]);
    support::type_text(&mut app, "look");
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert!(sends_of(&effects).is_empty(), "{effects:?}");
    let during = (top(&mut app), app.input());
    let second = next_text(&mut app, &first);
    let look = send_of(&support::update(
        &mut app,
        support::Msg::Reply(taken(&second)),
    ));
    support::update(&mut app, support::Msg::Reply(taken(&look)));
    assert_eq!(
        (during, look.text(), top(&mut app)),
        (
            (
                "[alpha/aria] (sending 1/2) (1 waiting)".to_owned(),
                String::new()
            ),
            "look",
            "[alpha/aria]".to_owned()
        )
    );
}

/// A notice takes the time of the clock at its own message, not the time of the last tick. The
/// clock is the virtual time of tokio, so the test does not wait.
#[tokio::test(start_paused = true)]
async fn a_notice_takes_the_time_of_its_message() {
    let start = tokio::time::Instant::now();
    let clock = move || i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
    let mut model = support::Client::new(["alpha/aria".to_owned()]);
    support::step(&mut model, &clock, support::Msg::Clock(clock()));
    // A quiet minute with no message.
    tokio::time::advance(Duration::from_secs(60)).await;
    support::type_text(&mut model, "hi");
    let send = support::send_of(&support::press(&mut model, KeyCode::Enter, Modifiers::NONE));
    let refused = support::refused(&send, "down");
    support::step(&mut model, &clock, support::Msg::Reply(refused));
    tokio::time::advance(Duration::from_millis(9_999)).await;
    support::step(&mut model, &clock, support::Msg::Tick(clock()));
    let before = model.shows_an_alert();
    tokio::time::advance(Duration::from_millis(1)).await;
    support::step(&mut model, &clock, support::Msg::Tick(clock()));
    assert_eq!((before, model.shows_an_alert()), (true, false));
}

#[tokio::test]
async fn no_frame_after_the_panic_hook() {
    let restore = Restore::default();
    Call::Send.scope(async { restore.note_panic() }).await;
    let mut model = start("laptop", mu_proto::GetClientConfigResponse::default(), 0);
    let mut terminal = Terminal::new(Links::new(Recorder::new(20, 4))).unwrap();
    let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");
    let backend = terminal.backend().inner();
    assert_eq!(
        (
            error.to_string(),
            backend.screen.buffer().clone(),
            &backend.log
        ),
        (
            "the send call panicked".to_owned(),
            Buffer::empty(ratatui::layout::Rect::new(0, 0, 20, 4)),
            &Vec::<String>::new()
        )
    );
}

#[tokio::test]
async fn no_frame_after_a_panic_outside_a_call() {
    let restore = Restore::default();
    restore.note_panic();
    let mut model = start("laptop", mu_proto::GetClientConfigResponse::default(), 0);
    let mut terminal = Terminal::new(Links::new(Recorder::new(20, 4))).unwrap();
    let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");
    let backend = terminal.backend().inner();
    assert_eq!(
        (
            error.to_string(),
            backend.screen.buffer().clone(),
            &backend.log
        ),
        (
            "a task of the client panicked".to_owned(),
            Buffer::empty(ratatui::layout::Rect::new(0, 0, 20, 4)),
            &Vec::<String>::new()
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_panic_wakes_the_wait() {
    let restore = Arc::new(Restore::default());
    let waiting = tokio::spawn({
        let restore = Arc::clone(&restore);
        async move { restore.woken().await.to_string() }
    });
    // The paused clock moves only when no task can run, so the wait began before the panic.
    tokio::time::sleep(Duration::from_millis(1)).await;
    // A panic hook runs on the thread of the panic, which need not be a thread of the runtime.
    std::thread::spawn(move || {
        restore.note_panic();
        restore.end_hook();
    })
    .join()
    .unwrap();
    let error = tokio::time::timeout(LIMIT, waiting)
        .await
        .expect("a wake before the time limit")
        .unwrap();
    assert_eq!(error, "a task of the client panicked");
}

#[tokio::test(start_paused = true)]
async fn no_wake_before_the_hook_ends() {
    let restore = Restore::default();
    restore.note_panic();
    let early = tokio::time::timeout(LIMIT, restore.woken()).await;
    restore.end_hook();
    let late = tokio::time::timeout(LIMIT, restore.woken()).await;
    assert_eq!(
        (early.is_err(), late.map(|error| error.to_string()).ok()),
        (true, Some("a task of the client panicked".to_owned()))
    );
}

#[tokio::test]
async fn no_step_after_the_panic_hook() {
    let restore = Restore::default();
    Call::Send.scope(async { restore.note_panic() }).await;
    let mut model = start("laptop", mu_proto::GetClientConfigResponse::default(), 0);
    support::type_text(&mut model, "hi");
    let enter = Msg::Terminal(TermEvent::Key(KeyEvent::new(
        KeyCode::Enter,
        Modifiers::NONE,
    )));
    let error = take(&mut model, &|| 0, enter, &restore).expect_err("no step");
    assert_eq!(
        (error.to_string(), model.input()),
        ("the send call panicked".to_owned(), "hi".to_owned())
    );
}
