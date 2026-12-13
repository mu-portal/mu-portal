//! The reply of one send: a refusal when the call fails or gives no answer in time.

use std::sync::Arc;
use std::time::Duration;

use mu_client::ClientError;
use mu_tui::screen::Restore;
use mu_tui::{
    CALL_LIMIT, Call, ControlError, Msg, Reply, control_error, control_of, draw_frame, next_reply,
    reason_of, reply_channel, reply_of, spawn_reply, start, take, within,
};
use ratatui::Terminal;
use ratatui::buffer::Buffer;
use support::Recorder;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

mod support;

const LIMIT: Duration = Duration::from_secs(3);

#[tokio::test(start_paused = true)]
async fn send_with_no_answer_is_refused() {
    let call = std::future::pending::<Result<(), String>>();
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    let Reply::Refused { reason, text, .. } = reply else {
        panic!("not refused: {reply:?}");
    };
    assert_eq!(text, "one");
    assert!(reason.contains("no answer in 30 s"), "{reason}");
}

#[tokio::test]
async fn failed_send_is_refused_with_its_reason() {
    let call = async { Err::<(), _>("not connected".to_owned()) };
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), LIMIT).await;
    assert_eq!(
        reply,
        Reply::Refused {
            world: "alpha/aria".to_owned(),
            text: "one".to_owned(),
            reason: "not connected".to_owned(),
        }
    );
}

#[tokio::test]
async fn answered_send_is_sent() {
    let reply = reply_of(
        async { Ok(()) },
        "alpha/aria".to_owned(),
        "one".to_owned(),
        LIMIT,
    )
    .await;
    assert_eq!(
        reply,
        Reply::Sent {
            world: "alpha/aria".to_owned(),
            text: "one".to_owned(),
        }
    );
}

/// A call that answers `Ok` after `delay` on the clock of the runtime.
async fn answer_after(delay: Duration) -> Result<(), String> {
    tokio::time::sleep(delay).await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn answer_just_inside_the_limit_is_sent() {
    let call = answer_after(CALL_LIMIT.saturating_sub(Duration::from_millis(1)));
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    assert!(matches!(reply, Reply::Sent { .. }), "{reply:?}");
}

#[tokio::test(start_paused = true)]
async fn answer_just_past_the_limit_is_refused() {
    let call = answer_after(CALL_LIMIT + Duration::from_millis(1));
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    assert!(matches!(reply, Reply::Refused { .. }), "{reply:?}");
}

#[tokio::test(start_paused = true)]
async fn list_with_no_answer_fails() {
    let call = std::future::pending::<Result<(), String>>();
    let listed = within(call, CALL_LIMIT, "").await;
    assert_eq!(listed, Err("the server gave no answer in 30 s".to_owned()));
}

/// A notice takes the time of the clock at its own message, not the time of the last tick. The
/// clock is the virtual time of tokio, so the test does not wait.
#[tokio::test(start_paused = true)]
async fn a_notice_takes_the_time_of_its_message() {
    let start = tokio::time::Instant::now();
    let clock = move || i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
    let mut model = mu_tui::Model::new(["alpha/aria".to_owned()]);
    mu_tui::step(&mut model, &clock, mu_tui::Msg::Clock(clock()));
    // A quiet minute with no message.
    tokio::time::advance(Duration::from_secs(60)).await;
    let refused = Reply::Refused {
        world: "alpha/aria".to_owned(),
        text: "hi".to_owned(),
        reason: "down".to_owned(),
    };
    mu_tui::step(&mut model, &clock, mu_tui::Msg::Reply(refused));
    tokio::time::advance(Duration::from_millis(9_999)).await;
    mu_tui::step(&mut model, &clock, mu_tui::Msg::Tick(clock()));
    let before = model.shows_an_alert();
    tokio::time::advance(Duration::from_millis(1)).await;
    mu_tui::step(&mut model, &clock, mu_tui::Msg::Tick(clock()));
    assert_eq!((before, model.shows_an_alert()), (true, false));
}

#[tokio::test(start_paused = true)]
async fn a_control_with_no_answer_failed() {
    let call = std::future::pending::<Result<(), ControlError>>();
    let Msg::Control { result, .. } = control_of(call, "alpha/aria".to_owned(), CALL_LIMIT).await
    else {
        panic!("not a control");
    };
    assert_eq!(
        result,
        Err(ControlError::Failed(
            "the server gave no answer in 30 s".to_owned()
        ))
    );
}

#[test]
fn the_code_of_a_control_error_names_a_refusal_or_a_failure() {
    let of = |code| {
        control_error(&ClientError {
            code,
            message: "m".to_owned(),
        })
    };
    let refusals = [
        "not_found",
        "failed_precondition",
        "invalid_argument",
        "out_of_range",
        "already_exists",
    ];
    for code in refusals {
        assert_eq!(of(code), ControlError::Refused("m".to_owned()));
    }
    for code in ["unavailable", "internal", "unknown", "deadline_exceeded"] {
        assert_eq!(of(code), ControlError::Failed(format!("{code}: m")));
    }
}

#[test]
fn a_refusal_reads_as_the_message_and_a_failure_keeps_its_code() {
    let of = |code: &'static str, message: &str| {
        reason_of(&ClientError {
            code,
            message: message.to_owned(),
        })
    };
    assert_eq!(of("failed_precondition", "not connected"), "not connected");
    assert_eq!(of("unavailable", "down"), "unavailable: down");
    assert_eq!(of("not_found", ""), "not_found: ");
}

#[test]
fn the_words_of_the_calls() {
    let words = [
        (Call::Send, "send"),
        (Call::List, "list"),
        (Call::Connect, "connect"),
        (Call::Disconnect, "disconnect"),
        (Call::Config, "config"),
        (Call::Layout, "layout"),
        (Call::Timer, "timer"),
    ];
    for (call, word) in words {
        assert_eq!(call.to_string(), word);
    }
}

/// A call whose task panics.
async fn panicking_call() -> Msg {
    tokio::task::yield_now().await;
    panic!("a call that panics");
}

/// The error of `next_reply` after a task of the kind `kind` panics. If `next_reply` waits for
/// the time limit of a call, the test fails.
async fn panic_of(kind: Call) -> String {
    let (replies, mut answers) = reply_channel();
    spawn_reply(&replies, kind, panicking_call());
    tokio::time::timeout(CALL_LIMIT, next_reply(&mut answers))
        .await
        .expect("an end before the time limit")
        .expect_err("a panic")
        .to_string()
}

#[tokio::test(start_paused = true)]
async fn a_send_whose_task_panics() {
    assert_eq!(panic_of(Call::Send).await, "the send call panicked");
}

#[tokio::test(start_paused = true)]
async fn a_list_whose_task_panics() {
    assert_eq!(panic_of(Call::List).await, "the list call panicked");
}

#[tokio::test(start_paused = true)]
async fn a_panic_wins_over_a_reply() {
    // If `next_reply` used an unbiased select, it would pick a ready branch at random, so 32
    // rounds fail on almost every run.
    let mut errors = Vec::new();
    for _ in 0..32 {
        let (replies, mut answers) = reply_channel();
        spawn_reply(&replies, Call::List, async { Msg::Tick(0) });
        spawn_reply(&replies, Call::Send, panicking_call());
        // The paused clock moves only when no task can run, so both calls ended before the read.
        tokio::time::sleep(Duration::from_millis(1)).await;
        errors.push(
            next_reply(&mut answers)
                .await
                .map_err(|error| error.to_string()),
        );
    }
    assert!(
        errors.iter().all(|error| error
            .as_ref()
            .is_err_and(|text| text == "the send call panicked")),
        "{errors:?}"
    );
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
