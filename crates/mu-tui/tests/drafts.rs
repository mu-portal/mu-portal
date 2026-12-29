//! The drafts of the editors: which draft comes into an editor, which text is the draft, and when
//! the client saves it. [`Rows`] stands for the file.

use std::future::pending;
use std::time::Duration;

use mu_config::layout::BlockName;
use mu_model::{Draft, DraftAnswer, DraftId, DraftStep, Input, Port, WorldId};
use mu_proto::GetClientConfigResponse;
use mu_tui::{EntryId, Msg as ModelMsg, save_last, view};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use termina::event::{Event, KeyCode, Modifiers};

use support::{
    Client, Effect, Msg, block, id, other_id, press, refused, reset_to, send_of, taken, type_text,
    update, world_as, world_of,
};

mod support;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";
const PAUSE: Duration = Duration::from_secs(1);
const TWO_EDITORS: &[&str] = &[
    "output",
    "editor below main",
    "editor as notes below editor",
];

/// A draft in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    id: DraftId,
    world: WorldId,
    editor: BlockName,
    text: String,
    is_free: bool,
}

/// The file of the drafts of a test, oldest draft first.
#[derive(Debug, Default)]
struct Rows {
    all: Vec<Row>,
    /// The count of the takes that the client gave.
    takes: usize,
    /// The count of the puts that the client gave.
    puts: usize,
    /// The count of the flushes that the client gave.
    flushes: usize,
    /// Whether each put fails.
    fails: bool,
    /// Whether each flush saves the puts that failed before.
    is_flush_saving: bool,
}

impl Rows {
    /// A file with the free drafts `drafts`: the world, the editor and the text of each one.
    fn with(drafts: &[(&str, &str, &str)]) -> Self {
        let rows = drafts.iter().map(|(world, editor, text)| Row {
            id: DraftId::generate(),
            world: id(world),
            editor: block(editor),
            text: (*text).to_owned(),
            is_free: true,
        });
        Self {
            all: rows.collect(),
            ..Self::default()
        }
    }

    fn answer(&mut self, step: DraftStep) -> DraftAnswer {
        match step {
            DraftStep::Take { ask, world, editor } => {
                self.takes += 1;
                let mut rows = self.all.iter_mut().rev();
                let found =
                    rows.find(|row| row.is_free && row.world == world && row.editor == editor);
                let draft = found.map(|row| {
                    row.is_free = false;
                    Draft {
                        id: row.id,
                        text: row.text.clone(),
                    }
                });
                return DraftAnswer::Found {
                    ask,
                    result: Ok(draft),
                };
            }
            DraftStep::Put { .. } if self.fails => {
                self.puts += 1;
                return DraftAnswer::Written(Err("the disk is full".to_owned()));
            }
            DraftStep::Put {
                id,
                world,
                editor,
                text,
                ..
            } => {
                self.puts += 1;
                self.all.retain(|row| row.id != id);
                self.all.push(Row {
                    id,
                    world,
                    editor,
                    text,
                    is_free: false,
                });
            }
            DraftStep::End { id } => {
                let count = self.all.len();
                self.all.retain(|row| row.id != id);
                return DraftAnswer::Written(Ok(self.all.len() < count));
            }
            DraftStep::Flush => {
                self.flushes += 1;
                return DraftAnswer::Written(Ok(self.is_flush_saving));
            }
        }
        DraftAnswer::Written(Ok(true))
    }

    /// Runs the steps of `app` until none is left.
    fn run(&mut self, app: &mut Client) {
        loop {
            let steps = app.take_draft_steps();
            if steps.is_empty() {
                return;
            }
            for step in steps {
                let answer = self.answer(step);
                app.answer_draft(answer);
            }
        }
    }

    /// Runs the steps that wait in `port`.
    fn serve(&mut self, port: &Port) {
        for effect in port.take().effects {
            if let mu_model::Effect::Draft(step) = effect {
                port.feed(Input::Draft(self.answer(step)));
            }
        }
    }

    /// The world, the editor and the text of each draft, oldest first.
    fn texts(&self) -> Vec<(WorldId, &str, &str)> {
        let rows = self.all.iter();
        rows.map(|row| (row.world, row.editor.as_str(), row.text.as_str()))
            .collect()
    }

    /// The text of the only draft, or none with no draft.
    fn only(&self) -> Option<&str> {
        assert!(self.all.len() < 2, "{:?}", self.all);
        self.all.first().map(|row| row.text.as_str())
    }
}

/// A client with the two worlds, whose first message asked for the drafts of `rows`.
fn client(rows: &mut Rows) -> Client {
    let mut app = asking();
    rows.run(&mut app);
    app
}

/// A client with the two worlds that waits for its drafts.
fn asking() -> Client {
    let mut app = Client::with_drafts([ARIA, BRYN].map(str::to_owned));
    update(&mut app, Msg::Clock(0));
    app
}

/// A client with the layout `lines`.
fn client_with(rows: &mut Rows, lines: &[&str]) -> Client {
    let mut app = Client::with_drafts([ARIA, BRYN].map(str::to_owned));
    set_layout(&mut app, lines);
    update(&mut app, Msg::Clock(0));
    rows.run(&mut app);
    app
}

fn set_layout(app: &mut Client, lines: &[&str]) {
    app.apply_config(GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    });
}

/// Ends the pause before a save, which has to run, and then the save.
fn pause(app: &mut Client, rows: &mut Rows) {
    assert_eq!(app.take_draft_waits(), [PAUSE]);
    update(app, Msg::Drafts);
    rows.run(app);
}

/// Quits `app`, whose steps `rows` answers. Gives the warning of the quit.
async fn quit(app: &mut Client, rows: &mut Rows) -> Option<String> {
    let (model, port) = app.split();
    save_last(model, async || {
        rows.serve(port);
        true
    })
    .await
}

fn text(app: &Client, editor: &str) -> String {
    app.text_of(app.focused().map(id), &block(editor))
        .unwrap_or_default()
}

fn key(app: &mut Client, code: KeyCode) -> Vec<Effect> {
    press(app, code, Modifiers::NONE)
}

fn run(app: &mut Client, entry: &str, arg: &str) {
    let entry = EntryId::named(entry).expect("an entry");
    let arg = Some(arg.to_owned());
    update(app, Msg::Run { entry, arg });
}

/// Sends `text` to the current world, and the server takes it.
fn send(app: &mut Client, text: &str) {
    type_text(app, text);
    let send = send_of(&key(app, KeyCode::Enter));
    update(app, Msg::Reply(taken(&send)));
}

/// A client that sent each of `texts`, oldest first, with an empty file.
fn with_history(rows: &mut Rows, texts: &[&str]) -> Client {
    let mut app = client(rows);
    for text in texts {
        send(&mut app, text);
    }
    rows.run(&mut app);
    app.take_draft_waits();
    update(&mut app, Msg::Drafts);
    assert_eq!(rows.only(), None);
    app
}

#[test]
fn a_draft_comes_with_the_cursor_at_its_end() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one\ntwo")]);
    let mut app = client(&mut rows);
    type_text(&mut app, "x");
    assert_eq!(text(&app, "editor"), "one\ntwox");
}

#[test]
fn each_editor_gets_its_draft_one_time() {
    let mut rows = Rows::with(&[
        (ARIA, "editor", "older"),
        (ARIA, "editor", "one"),
        (ARIA, "notes", "two"),
    ]);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    update(&mut app, Msg::Clock(1));
    rows.run(&mut app);
    let texts = [text(&app, "editor"), text(&app, "notes")];
    assert_eq!(texts, ["one", "two"]);
    assert_eq!((rows.takes, rows.puts), (2, 0));
}

#[test]
fn each_world_has_its_draft() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one"), (BRYN, "editor", "two")]);
    let mut app = client(&mut rows);
    assert_eq!(rows.takes, 1);
    run(&mut app, "world-switch", BRYN);
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "two");
    run(&mut app, "world-switch", ARIA);
    assert_eq!(text(&app, "editor"), "one");
}

#[test]
fn a_layout_that_brings_an_editor() {
    let mut rows = Rows::with(&[(ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    assert!(rows.all[0].is_free);
    set_layout(&mut app, TWO_EDITORS);
    rows.run(&mut app);
    assert_eq!(text(&app, "notes"), "two");
}

#[test]
fn typed_text_goes_below_the_draft() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one")]);
    let mut app = asking();
    type_text(&mut app, "x");
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "one\nx");
    let draft = rows.all[0].id;
    pause(&mut app, &mut rows);
    assert_eq!((rows.only(), rows.all[0].id), (Some("one\nx"), draft));
    type_text(&mut app, "y");
    assert_eq!(text(&app, "editor"), "one\nxy");
}

#[test]
fn a_draft_that_comes_during_a_walk() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one")]);
    let mut app = asking();
    let step = app.take_draft_steps().remove(0);
    send(&mut app, "old");
    key(&mut app, KeyCode::Up);
    let answer = rows.answer(step);
    app.answer_draft(answer);
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "old");
    assert_eq!(rows.only(), Some("one"));
}

#[tokio::test]
async fn a_quit_before_the_draft_comes() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one")]);
    let mut app = asking();
    let _no_answer = app.take_draft_steps();
    type_text(&mut app, "x");
    quit(&mut app, &mut rows).await;
    let aria = id(ARIA);
    assert_eq!(
        rows.texts(),
        [(aria, "editor", "one"), (aria, "editor", "x")]
    );
}

#[test]
fn a_step_through_the_history_saves_nothing() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["older", "old"]);
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    let puts = rows.puts;
    for (code, shown) in [
        (KeyCode::Up, "old"),
        (KeyCode::Up, "older"),
        (KeyCode::Down, "old"),
        (KeyCode::Down, "one"),
    ] {
        key(&mut app, code);
        rows.run(&mut app);
        assert_eq!(text(&app, "editor"), shown);
        assert_eq!(app.take_draft_waits(), [Duration::ZERO; 0]);
        assert_eq!((rows.only(), rows.puts), (Some("one"), puts));
    }
}

#[tokio::test]
async fn a_quit_during_a_walk() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("one"));
}

#[tokio::test]
async fn a_choice_of_the_history_search() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    // The text of the editor is the first search text.
    type_text(&mut app, "ol");
    // The box of the search opens only on a screen with room for it.
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("a terminal");
    let drawn = terminal.draw(|frame| view(&mut app, frame));
    drawn.expect("a frame");
    press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    key(&mut app, KeyCode::Enter);
    assert_eq!(text(&app, "editor"), "old");
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("ol"));
}

#[tokio::test]
async fn an_edited_entry_is_the_draft() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::End);
    type_text(&mut app, "er");
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("older"));
}

#[tokio::test]
async fn an_entry_that_is_edited_back_is_the_draft() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::End);
    type_text(&mut app, "x");
    key(&mut app, KeyCode::Backspace);
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("old"));
}

#[tokio::test]
async fn a_walk_back_after_an_edited_entry() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["first", "old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    type_text(&mut app, "x");
    pause(&mut app, &mut rows);
    assert_eq!(rows.only(), Some("xold"));
    key(&mut app, KeyCode::Up);
    assert_eq!(text(&app, "editor"), "first");
    key(&mut app, KeyCode::Down);
    key(&mut app, KeyCode::Down);
    assert_eq!(text(&app, "editor"), "one");
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("one"));
}

#[test]
fn a_send_of_an_entry_ends_the_draft() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Enter);
    rows.run(&mut app);
    assert_eq!(rows.only(), None);
}

#[tokio::test]
async fn a_second_walk_keeps_its_own_text() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Enter);
    type_text(&mut app, "two");
    key(&mut app, KeyCode::Up);
    assert_eq!(text(&app, "editor"), "old");
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.only(), Some("two"));
}

#[tokio::test]
async fn a_walk_in_two_editors_of_one_world() {
    let mut rows = Rows::default();
    let mut app = client_with(&mut rows, TWO_EDITORS);
    send(&mut app, "first");
    send(&mut app, "old");
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    type_text(&mut app, "two");
    key(&mut app, KeyCode::Up);
    let shown = [text(&app, "editor"), text(&app, "notes")];
    assert_eq!(shown, ["old", "first"]);
    quit(&mut app, &mut rows).await;
    let aria = id(ARIA);
    rows.all
        .sort_unstable_by(|one, other| one.editor.as_str().cmp(other.editor.as_str()));
    assert_eq!(
        rows.texts(),
        [(aria, "editor", "one"), (aria, "notes", "two")]
    );
}

#[test]
fn a_change_is_saved_after_one_second() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    rows.run(&mut app);
    assert_eq!(rows.puts, 0);
    pause(&mut app, &mut rows);
    assert_eq!((rows.only(), rows.puts), (Some("one"), 1));
    assert_eq!(app.take_draft_waits(), [Duration::ZERO; 0]);
}

#[test]
fn three_seconds_of_typing_make_three_saves() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    let mut end = None;
    for now in (0..=3_000).step_by(100) {
        if end == Some(now) {
            update(&mut app, Msg::Drafts);
            rows.run(&mut app);
            end = None;
        }
        type_text(&mut app, "x");
        if let [wait] = app.take_draft_waits()[..] {
            assert_eq!((wait, end), (PAUSE, None));
            end = Some(now + 1_000);
        }
    }
    assert_eq!(rows.puts, 3);
}

#[test]
fn a_send_ends_the_draft_at_once() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    let draft = rows.all[0].id;
    let sent = send_of(&key(&mut app, KeyCode::Enter));
    rows.run(&mut app);
    assert_eq!((rows.only(), app.take_draft_waits()), (None, Vec::new()));

    update(&mut app, Msg::Reply(refused(&sent, "no")));
    assert_eq!(text(&app, "editor"), "one");
    pause(&mut app, &mut rows);
    assert_eq!(rows.only(), Some("one"));
    assert_ne!(rows.all[0].id, draft);
}

#[test]
fn a_clear_ends_the_draft_at_once() {
    let mut rows = Rows::with(&[(ARIA, "editor", "o")]);
    let mut app = client(&mut rows);
    key(&mut app, KeyCode::Backspace);
    rows.run(&mut app);
    assert_eq!(rows.only(), None);
}

#[test]
fn text_of_no_world_is_saved_with_its_first_world() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one")]);
    let mut app = Client::starting_with_drafts();
    update(&mut app, Msg::Clock(0));
    type_text(&mut app, "x");
    rows.run(&mut app);
    assert_eq!((rows.takes, app.take_draft_waits()), (0, Vec::new()));
    update(&mut app, Msg::Listed(Ok(vec![world_of(ARIA)])));
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "one\nx");
}

#[test]
fn a_rename_saves_the_draft_with_the_new_name() {
    let mut rows = Rows::with(&[(ARIA, "log", "old"), (ARIA, "notes", "one")]);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    let draft = rows.all[1].id;
    run(&mut app, "block-rename", "notes log");
    rows.run(&mut app);
    pause(&mut app, &mut rows);
    assert_eq!(text(&app, "log"), "one");
    let aria = id(ARIA);
    assert_eq!(rows.texts(), [(aria, "log", "old"), (aria, "log", "one")]);
    assert_eq!(rows.all[1].id, draft);
}

#[test]
fn a_rename_before_the_draft_comes() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one")]);
    let mut app = Client::with_drafts([ARIA.to_owned()]);
    set_layout(&mut app, TWO_EDITORS);
    update(&mut app, Msg::Clock(0));
    let steps = app.take_draft_steps();
    run(&mut app, "block-rename", "notes log");
    for step in steps {
        let answer = rows.answer(step);
        app.answer_draft(answer);
    }
    rows.run(&mut app);
    assert_eq!(text(&app, "log"), "one");
    pause(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(id(ARIA), "log", "one")]);
}

#[tokio::test]
async fn a_rename_just_before_a_quit() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one")]);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    run(&mut app, "block-rename", "notes log");
    quit(&mut app, &mut rows).await;
    assert_eq!(rows.texts(), [(id(ARIA), "log", "one")]);
}

#[test]
fn a_draft_follows_its_world_to_another_id() {
    let mut rows = Rows::with(&[(ARIA, "editor", "one")]);
    let mut app = client(&mut rows);
    let draft = rows.all[0].id;
    update(&mut app, Msg::Client(reset_to(0, 0)));
    let aria = world_as(ARIA, other_id(ARIA));
    update(&mut app, Msg::Listed(Ok(vec![aria, world_of(BRYN)])));
    rows.run(&mut app);
    pause(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(other_id(ARIA), "editor", "one")]);
    assert_eq!(rows.all[0].id, draft);
}

#[tokio::test]
async fn a_quit_runs_a_failed_save_again() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    rows.fails = true;
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    assert_eq!(text(&app, "editor"), "one");
    rows.fails = false;
    quit(&mut app, &mut rows).await;
    assert_eq!((rows.puts, rows.flushes), (1, 1));
}

#[tokio::test]
async fn a_quit_gives_the_warning_that_no_frame_showed() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    rows.fails = true;
    type_text(&mut app, "one");
    let warning = quit(&mut app, &mut rows).await;
    let full = "the drafts are not saved: the disk is full";
    assert_eq!(warning.as_deref(), Some(full));
}

#[tokio::test]
async fn a_quit_whose_second_try_works_gives_no_warning() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    rows.fails = true;
    rows.is_flush_saving = true;
    type_text(&mut app, "one");
    assert_eq!(quit(&mut app, &mut rows).await, None);
    assert_eq!((rows.puts, rows.flushes), (1, 1));
}

#[tokio::test]
async fn a_quit_does_not_repeat_a_warning() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    rows.fails = true;
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    type_text(&mut app, "x");
    assert_eq!(quit(&mut app, &mut rows).await, None);
}

#[test]
fn a_text_over_the_limit_and_then_a_clear() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    pause(&mut app, &mut rows);
    let more = "a".repeat(mu_model::DRAFT_MAX);
    update(&mut app, Msg::Terminal(Event::Paste(more)));
    pause(&mut app, &mut rows);
    assert_eq!(rows.only(), Some("one"));
    press(&mut app, KeyCode::Char('u'), Modifiers::CONTROL);
    rows.run(&mut app);
    assert_eq!(rows.only(), None);
}

#[tokio::test(start_paused = true)]
async fn a_quit_with_a_save_that_never_ends() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    let start = tokio::time::Instant::now();
    let (model, _port) = app.split();
    let warning = save_last(model, async || pending().await).await;
    assert_eq!(start.elapsed(), Duration::from_secs(2));
    let not_ended = "the drafts are not saved: the last save did not end";
    assert_eq!(warning.as_deref(), Some(not_ended));
}

#[tokio::test(start_paused = true)]
async fn a_quit_with_no_driver() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    let start = tokio::time::Instant::now();
    let (model, _port) = app.split();
    let warning = save_last(model, async || false).await;
    assert!(warning.is_some());
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[test]
fn the_end_of_the_pause_gives_the_message_of_the_save() {
    let msg = mu_tui::ended(mu_tui::Timer::Drafts, || 0);
    assert!(matches!(msg, ModelMsg::Drafts), "{msg:?}");
}
