//! The replies of the calls of the terminal client, and the time of a notice.

use std::sync::Arc;
use std::time::Duration;

use mu_model::Call;
use mu_tui::screen::Restore;
use mu_tui::{Msg, draw_frame, take};
use ratatui::Terminal;
use ratatui::buffer::Buffer;
use support::{Recorder, start};
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

mod support;

const LIMIT: Duration = Duration::from_secs(3);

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
    let mut terminal = Terminal::new(Recorder::new(20, 4)).unwrap();
    let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");
    let backend = terminal.backend();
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
    let mut terminal = Terminal::new(Recorder::new(20, 4)).unwrap();
    let error = draw_frame(&mut terminal, &mut model, &restore).expect_err("no frame");
    let backend = terminal.backend();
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
