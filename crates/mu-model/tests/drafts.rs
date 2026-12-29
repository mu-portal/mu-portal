//! The drafts of the core: the calls against a real file in a directory of the test, and the
//! answers that a test gives.

use std::fs;
use std::future::pending;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};

use futures::future::BoxFuture;
use mu_client::{ApiStream, ApiTransport, OpenError, PortalClient, WorldId};
use mu_config::Kind;
use mu_config::layout::BlockName;
use mu_model::{
    Change, Core, DRAFT_MAX, DraftAnswer, DraftId, DraftStep, Effect, FoundDraft, Input, Level,
    Listener, NoticeInfo, Setup, Snapshot, StatePart, core, drive,
};
use tempfile::TempDir;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tracing::field::{Field, Visit};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

use support::{ARIA, BRYN, Rig, id, named, notice, parts, reply};

mod support;

/// A server whose calls never end. A draft needs none of them.
struct Silent;

impl ApiTransport for Silent {
    fn name(&self) -> &'static str {
        "silent"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        Box::pin(pending())
    }
}

struct Hears(mpsc::UnboundedSender<Change>);

impl Listener for Hears {
    fn changed(&self, change: Change) {
        // The test can end before the driver.
        let _ = self.0.send(change);
    }
}

/// A client with a core that a driver runs.
struct Client {
    core: Core,
    changes: mpsc::UnboundedReceiver<Change>,
    driver: JoinHandle<mu_model::Panic>,
}

impl Drop for Client {
    fn drop(&mut self) {
        self.driver.abort();
    }
}

fn setup(drafts: Option<&Path>) -> Setup {
    Setup {
        configuration: Some(reply("1")),
        worlds: Some(vec![named(ARIA), named(BRYN)]),
        drafts: drafts.map(Path::to_owned),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    }
}

impl Client {
    /// Starts a client whose data directory is `dir`.
    fn new(dir: &Path) -> Self {
        let (core, port) = core(setup(Some(dir)));
        let (sender, changes) = mpsc::unbounded_channel();
        let client = PortalClient::over(Silent);
        let driver = tokio::spawn(drive(port, client, Arc::new(Hears(sender))));
        Self {
            core,
            changes,
            driver,
        }
    }

    /// Waits for a change after which `is` is true for the snapshot.
    async fn until(&mut self, is: impl Fn(&Snapshot) -> bool) {
        while !is(&self.core.snapshot()) {
            self.changes.recv().await.expect("a change");
        }
    }

    /// Saves `text` in the editor `editor` of `alpha/aria`, and waits for the end of the save.
    async fn save(&mut self, draft: Option<DraftId>, text: &str) -> Option<DraftId> {
        let saved = self
            .core
            .save_draft(draft, id(ARIA), editor("editor"), text.to_owned());
        self.saved().await;
        saved
    }

    async fn saved(&mut self) {
        self.until(|now| now.drafts_waiting == 0).await;
    }

    /// The answers to an ask for the editor `name` of `alpha/aria`, whose number this checks.
    async fn ask(&mut self, name: &str) -> Vec<Option<String>> {
        let ask = self.core.ask_draft(id(ARIA), editor(name));
        self.until(|now| now.drafts_found > 0).await;
        let found = self.core.take_drafts();
        found
            .into_iter()
            .map(|each| {
                assert_eq!(each.ask, ask);
                each.draft.map(|draft| draft.text)
            })
            .collect()
    }

    fn alert(&self) -> Option<NoticeInfo> {
        self.core.snapshot().alert.map(|alert| alert.notice)
    }
}

fn editor(name: &str) -> BlockName {
    BlockName::new(name).unwrap()
}

fn data_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    set_mode(dir.path(), 0o700);
    dir
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// The id, the editor and the text of each draft in the file of `dir`.
fn rows(dir: &Path) -> Vec<(String, String, String)> {
    let conn = rusqlite::Connection::open(dir.join("drafts.db")).unwrap();
    let mut statement = conn
        .prepare("SELECT id, editor, text FROM drafts ORDER BY id")
        .unwrap();
    let rows = statement
        .query_map([], |row| {
            Ok((row.get("id")?, row.get("editor")?, row.get("text")?))
        })
        .unwrap();
    rows.map(Result::unwrap).collect()
}

fn row(id: Option<DraftId>, text: &str) -> (String, String, String) {
    let id = id.expect("an id").to_string();
    (id, "editor".to_owned(), text.to_owned())
}

/// Stores the draft `text` of `editor` with a client that then ends.
fn free_draft(dir: &Path, world: WorldId, name: &str, text: &str) -> DraftId {
    let store = mu_drafts::DraftStore::open(dir).unwrap();
    let id = DraftId::generate();
    store.put(id, world, &editor(name), text, 1).unwrap();
    id
}

#[tokio::test]
async fn a_free_draft_comes_one_time() {
    let dir = data_dir();
    let id = free_draft(dir.path(), support::id(ARIA), "editor", "one");
    let mut client = Client::new(dir.path());
    let ask = client.core.ask_draft(support::id(ARIA), editor("editor"));
    client.until(|now| now.drafts_found == 1).await;
    let found = client.core.take_drafts();
    let draft = mu_model::Draft {
        id,
        text: "one".to_owned(),
    };
    let draft = Some(draft);
    assert_eq!(found, [FoundDraft { ask, draft }]);
    assert_eq!(client.core.take_drafts(), []);
}

#[tokio::test]
async fn an_editor_with_no_draft() {
    let dir = data_dir();
    free_draft(dir.path(), id(ARIA), "notes", "two");
    free_draft(dir.path(), id(BRYN), "editor", "three");
    let mut client = Client::new(dir.path());
    assert_eq!(client.ask("editor").await, [None]);
}

#[test]
fn a_core_with_no_file() {
    let rig = Rig::of(setup(None));
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"));
    assert_eq!(rig.core.take_drafts(), [FoundDraft { ask, draft: None }]);
    let saved = rig
        .core
        .save_draft(None, id(ARIA), editor("editor"), "one".to_owned());
    rig.core.flush_drafts();
    let now = rig.core.snapshot();
    assert_eq!((saved, now.drafts_waiting, now.alert), (None, 0, None));
}

#[tokio::test]
async fn the_last_text_wins() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let mut draft = None;
    for number in 0..20 {
        let text = format!("text {number}");
        let next = client
            .core
            .save_draft(draft, id(ARIA), editor("editor"), text);
        assert!(draft.is_none() || next == draft);
        draft = next;
    }
    client.saved().await;
    assert_eq!(rows(dir.path()), [row(draft, "text 19")]);
}

#[tokio::test]
async fn an_empty_text_ends_the_draft() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let draft = client.save(None, "one").await;
    assert_eq!(client.save(draft, "").await, None);
    assert_eq!(rows(dir.path()), []);
    let next = client.save(None, "two").await;
    assert_ne!(next, draft);
}

#[test]
fn the_snapshot_counts_the_saves_until_they_end() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let save = |text: &str| {
        rig.core
            .save_draft(None, id(ARIA), editor("editor"), text.to_owned())
    };
    save("one");
    save("two");
    assert_eq!(rig.core.snapshot().drafts_waiting, 2);
    let _ = rig.port.take();
    for waiting in [1, 0] {
        let ended = DraftAnswer::Written(Ok(true));
        rig.port.feed(Input::Draft(ended));
        assert_eq!(rig.core.snapshot().drafts_waiting, waiting);
        let change = rig.port.take().change.map(|change| change.what);
        assert_eq!(change, Some(parts(&[StatePart::Drafts])));
    }
}

#[test]
fn only_a_write_that_works_lets_a_failed_one_warn_again() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let alert = || rig.core.snapshot().alert;
    let written = |result| {
        let one = "one".to_owned();
        let _ = rig.core.save_draft(None, id(ARIA), editor("editor"), one);
        rig.port.feed(Input::Draft(DraftAnswer::Written(result)));
        assert_eq!(rig.core.snapshot().drafts_waiting, 0);
    };
    let full = || Err("the disk is full".to_owned());
    written(full());
    let first = alert().expect("a warning");
    let warning = notice(Level::Warning, "the drafts are not saved: the disk is full");
    assert_eq!(first.notice, warning);

    let ask = rig.core.ask_draft(id(BRYN), editor("editor"));
    let result = Ok(None);
    rig.port
        .feed(Input::Draft(DraftAnswer::Found { ask, result }));
    written(full());
    assert_eq!(alert().map(|alert| alert.id), Some(first.id));

    // The file did not change.
    written(Ok(false));
    written(full());
    assert_eq!(alert().map(|alert| alert.id), Some(first.id));

    written(Ok(true));
    written(full());
    assert_ne!(alert().map(|alert| alert.id), Some(first.id));
}

#[test]
fn an_answer_names_only_the_drafts() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"));
    let step = DraftStep::Take {
        ask,
        world: id(ARIA),
        editor: editor("editor"),
    };
    assert_eq!(rig.port.take().effects, [Effect::Draft(step)]);
    let result = Ok(None);
    rig.port
        .feed(Input::Draft(DraftAnswer::Found { ask, result }));
    let change = rig.port.take().change.map(|change| change.what);
    assert_eq!(change, Some(parts(&[StatePart::Drafts])));
}

#[tokio::test]
async fn the_largest_text_and_one_byte_more() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let largest = "a".repeat(DRAFT_MAX);
    let draft = client.save(None, &largest).await;
    assert_eq!(rows(dir.path()), [row(draft, &largest)]);
    assert_eq!(client.alert(), None);

    let draft = client.save(draft, "one").await;
    let over = "a".repeat(DRAFT_MAX + 1);
    for _ in 0..2 {
        assert_eq!(client.save(draft, &over).await, draft);
    }
    assert_eq!(rows(dir.path()), [row(draft, "one")]);
    let warning = "the text of the editor editor is over 1 MiB, so its draft is not saved";
    let warning = notice(Level::Warning, warning);
    assert_eq!(client.alert(), Some(warning));

    assert_eq!(client.save(draft, "two").await, draft);
    assert_eq!(rows(dir.path()), [row(draft, "two")]);
}

#[test]
fn each_text_over_the_limit_after_one_that_fits_gives_a_warning() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let alert = || rig.core.snapshot().alert.map(|alert| alert.id);
    let over = "a".repeat(DRAFT_MAX + 1);
    let save = |text: &str| {
        rig.core
            .save_draft(None, id(ARIA), editor("editor"), text.to_owned())
    };
    assert_eq!(save(&over), None);
    let first = alert();
    save(&over);
    assert_eq!(alert(), first);
    save("one");
    save(&over);
    let second = alert();
    assert_ne!(second, first);
    // A new editor with this name asks for its draft first.
    let _ = rig.core.ask_draft(id(ARIA), editor("editor"));
    save(&over);
    assert_ne!(alert(), second);
}

#[tokio::test]
async fn a_clear_after_a_text_over_the_limit() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let draft = client.save(None, "one").await;
    let draft = client.save(draft, &"a".repeat(DRAFT_MAX + 1)).await;
    client.save(draft, "").await;
    assert_eq!(rows(dir.path()), []);
}

#[tokio::test]
async fn a_file_that_does_not_open() {
    let dir = data_dir();
    let path = dir.path().join("drafts.db");
    fs::write(&path, "not a database").unwrap();
    set_mode(&path, 0o600);
    let mut client = Client::new(dir.path());
    assert_eq!(client.ask("editor").await, [None]);
    let warning = client.alert().expect("a warning");
    assert_eq!(warning.level, Level::Warning);
    let start = format!("the drafts are not saved: {}", path.display());
    assert!(warning.text.starts_with(&start), "{}", warning.text);
    client.save(None, "one").await;
    client.core.flush_drafts();
    client.saved().await;
    assert_eq!(fs::read_to_string(&path).unwrap(), "not a database");
}

/// SQLite makes its journal beside the file, so a directory that takes no file fails each write.
#[tokio::test]
async fn a_failed_save_and_a_failed_end_run_again() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let ended = client.save(None, "ended").await;
    set_mode(dir.path(), 0o500);
    let draft = client.save(None, "one").await;
    client.save(ended, "").await;
    let warning = client.core.snapshot().alert.expect("a warning");
    client.save(draft, "two").await;
    let again = client.core.snapshot().alert.expect("a warning");
    assert_eq!(again.id, warning.id);

    set_mode(dir.path(), 0o700);
    assert_eq!(rows(dir.path()), [row(ended, "ended")]);
    client.core.flush_drafts();
    client.saved().await;
    assert_eq!(rows(dir.path()), [row(draft, "two")]);

    set_mode(dir.path(), 0o500);
    client.save(draft, "three").await;
    let next = client.core.snapshot().alert.expect("a warning");
    assert_ne!(next.id, warning.id);
    // The removal of the directory needs the mode.
    set_mode(dir.path(), 0o700);
}

#[tokio::test]
async fn the_end_of_a_draft_that_the_file_never_held() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    // The first answer comes after the open of the file.
    assert_eq!(client.ask("editor").await, [None]);
    set_mode(dir.path(), 0o500);
    let draft = client.save(None, "one").await;
    let warning = client.core.snapshot().alert.expect("a warning");
    client.save(draft, "").await;
    client.save(None, "two").await;
    let again = client.core.snapshot().alert.expect("a warning");
    assert_eq!(again.id, warning.id);
    // The removal of the directory needs the mode.
    set_mode(dir.path(), 0o700);
}

#[tokio::test]
async fn a_warning_goes_when_the_save_works() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    // The first answer comes after the open of the file.
    assert_eq!(client.ask("editor").await, [None]);
    set_mode(dir.path(), 0o500);
    client.save(None, "one").await;
    assert!(client.core.snapshot().alert.is_some());
    set_mode(dir.path(), 0o700);
    client.core.flush_drafts();
    client.saved().await;
    assert_eq!(client.core.snapshot().alert, None);
}

/// The outcome of each count of a step of the file.
#[derive(Clone, Default)]
struct Outcomes(Arc<Mutex<Vec<String>>>);

struct Outcome(Option<String>);

impl Visit for Outcome {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "mu.draft.outcome" {
            self.0 = Some(value.to_owned());
        }
    }

    fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
}

impl<S: tracing::Subscriber> Layer<S> for Outcomes {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        let mut outcome = Outcome(None);
        event.record(&mut outcome);
        self.0.lock().unwrap().extend(outcome.0);
    }
}

#[tokio::test]
async fn each_step_of_the_file_counts() {
    let outcomes = Outcomes::default();
    // The runtime of the test has one thread, so the driver sees the subscriber.
    let subscriber = tracing_subscriber::registry().with(outcomes.clone());
    let _guard = tracing::subscriber::set_default(subscriber);
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    client.ask("editor").await;
    client.save(None, "one").await;
    set_mode(dir.path(), 0o500);
    client.save(None, "two").await;
    set_mode(dir.path(), 0o700);
    assert_eq!(*outcomes.0.lock().unwrap(), ["ok", "ok", "error"]);
}
