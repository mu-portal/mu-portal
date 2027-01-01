//! The drafts of the core: the calls against a real file in a directory of the test, and the
//! answers that a test gives.

use std::collections::HashSet;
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
    Change, Changed, Core, DRAFT_MAX, Draft, DraftAnswer, DraftAsk, DraftHolder, DraftId,
    DraftRefusal, DraftReply, DraftStep, DraftTarget, Effect, Input, Level, ListedDraft, Listener,
    NoticeInfo, ReadError, Setup, Snapshot, StatePart, UnsavedDrafts, core, drive,
};
use tempfile::TempDir;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tracing::field::{Field, Visit};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

use support::{ARIA, BRYN, Rig, id, named, notice, other_id, parts, reply};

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
    driver: JoinHandle<Result<(), mu_model::Panic>>,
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
        ..Setup::new(Kind::Tui)
    }
}

impl Client {
    /// Starts a client whose data directory is `dir`.
    fn new(dir: &Path) -> Self {
        let (core, port) = core(setup(Some(dir)));
        let (sender, changes) = mpsc::unbounded_channel();
        let client = PortalClient::over(Silent);
        let driver = tokio::spawn(drive(port, client, None, Arc::new(Hears(sender))));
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
            .save_draft(draft, id(ARIA), editor("editor"), None, text.to_owned());
        self.saved().await;
        saved
    }

    async fn saved(&mut self) {
        self.until(|now| now.drafts_waiting == 0).await;
    }

    /// The answers to an ask for the editor `name` of `alpha/aria`, whose number this checks.
    async fn ask(&mut self, name: &str) -> Vec<Option<String>> {
        let ask = self.core.ask_draft(id(ARIA), editor(name), None);
        let found = self.replies().await;
        found
            .into_iter()
            .map(|each| match each {
                DraftReply::Found { ask: of, draft } if of == ask => draft.map(|draft| draft.text),
                other => panic!("another answer: {other:?}"),
            })
            .collect()
    }

    /// The next answers.
    async fn replies(&mut self) -> Vec<DraftReply> {
        self.until(|now| now.drafts_found > 0).await;
        self.core.take_drafts()
    }

    /// The answer to a list of the drafts.
    async fn list(&mut self) -> Result<Vec<ListedDraft>, String> {
        let ask = self.core.list_drafts();
        match one(self.replies().await) {
            DraftReply::Listed { ask: of, result } if of == ask => result,
            other => panic!("another answer: {other:?}"),
        }
    }

    /// The text and the holder of each draft of the list.
    async fn listed(&mut self) -> Vec<(String, DraftHolder)> {
        let drafts = self.list().await.unwrap();
        drafts.into_iter().map(|it| (it.text, it.holder)).collect()
    }

    /// The answer to a pull of `draft` into the editor `editor` of `alpha/aria`.
    async fn pull(
        &mut self,
        draft: DraftId,
        leave: Option<DraftId>,
    ) -> Result<Draft, DraftRefusal> {
        let ask = self
            .core
            .pull_draft(draft, id(ARIA), editor("editor"), None, leave);
        match one(self.replies().await) {
            DraftReply::Pulled { ask: of, result } if of == ask => result,
            other => panic!("another answer: {other:?}"),
        }
    }

    /// The answer to a delete of `draft`, whose text in the list is `shown`.
    async fn delete(&mut self, draft: DraftId, shown: &str) -> Result<(), DraftRefusal> {
        let ask = self.core.delete_draft(draft, shown.to_owned());
        match one(self.replies().await) {
            DraftReply::Deleted { ask: of, result } if of == ask => result,
            other => panic!("another answer: {other:?}"),
        }
    }

    fn alert(&self) -> Option<NoticeInfo> {
        self.core.snapshot().alert.map(|alert| alert.notice)
    }
}

fn one(mut replies: Vec<DraftReply>) -> DraftReply {
    assert_eq!(replies.len(), 1, "{replies:?}");
    replies.remove(0)
}

fn editor(name: &str) -> BlockName {
    BlockName::new(name).unwrap()
}

/// The drafts `ids`, which a full disk does not take.
fn disk_full(ids: &[Option<DraftId>]) -> UnsavedDrafts {
    UnsavedDrafts {
        ids: named_ids(ids),
        reason: "the disk is full".to_owned(),
    }
}

fn named_ids(ids: &[Option<DraftId>]) -> HashSet<DraftId> {
    ids.iter().map(|id| id.expect("a draft")).collect()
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
    store.put(id, world, &editor(name), None, text, 1).unwrap();
    id
}

#[tokio::test]
async fn a_free_draft_comes_one_time() {
    let dir = data_dir();
    let id = free_draft(dir.path(), support::id(ARIA), "editor", "one");
    let mut client = Client::new(dir.path());
    let ask = client
        .core
        .ask_draft(support::id(ARIA), editor("editor"), None);
    client.until(|now| now.drafts_found == 1).await;
    let found = client.core.take_drafts();
    let text = "one".to_owned();
    let draft = Some(Draft { id, text });
    assert_eq!(found, [DraftReply::Found { ask, draft }]);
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
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"), None);
    assert_eq!(
        rig.core.take_drafts(),
        [DraftReply::Found { ask, draft: None }]
    );
    let save = |draft, text: &str| {
        let place = (id(ARIA), editor("editor"));
        rig.core
            .save_draft(draft, place.0, place.1, None, text.to_owned())
    };
    assert_eq!((save(None, ""), rig.core.snapshot().alert), (None, None));
    assert_eq!(rig.core.unsaved_draft(), None);
    let saved = save(None, "one");
    assert!(saved.is_some());
    rig.core.flush_drafts();
    let reason = "this client has no file for the drafts".to_owned();
    let warning = notice(
        Level::Warning,
        &format!("the drafts are not saved: {reason}"),
    );
    assert_eq!(rig.core.unsaved_draft(), Some(reason));
    let now = rig.core.snapshot();
    assert_eq!(now.unsaved_drafts, named_ids(&[saved]));
    assert_eq!(now.drafts_waiting, 0);
    let first = now.alert.expect("a warning");
    assert_eq!(first.notice, warning);
    assert_eq!(save(saved, "two"), saved);
    while rig.port.take().change.is_some() {}
    assert_eq!(save(saved, ""), None);
    let change = rig.port.take().change.map(|change| change.what);
    assert_eq!(change, Some(parts(&[StatePart::Drafts])));
    assert_eq!(rig.core.unsaved_draft(), None);
    assert_eq!(rig.core.snapshot().unsaved_drafts, named_ids(&[]));
    // The next text gives no second warning.
    assert!(save(None, "three").is_some());
    assert_eq!(rig.core.snapshot().alert, Some(first));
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
            .save_draft(draft, id(ARIA), editor("editor"), None, text);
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
            .save_draft(None, id(ARIA), editor("editor"), None, text.to_owned())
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
fn the_snapshot_names_a_draft_from_its_failure_until_a_save_works() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let one = "one".to_owned();
    let draft = rig
        .core
        .save_draft(None, id(ARIA), editor("editor"), None, one);
    let now = rig.core.snapshot();
    // A save that runs is no failure.
    assert_eq!(
        (now.drafts_waiting, now.unsaved_drafts),
        (1, named_ids(&[]))
    );
    let written = |result| {
        // Only the changes of this answer count.
        while rig.port.take().change.is_some() {}
        rig.port.feed(Input::Draft(DraftAnswer::Written(result)));
        // The warning also writes a line, which is a change of its own.
        let changes: Vec<Changed> =
            std::iter::from_fn(|| rig.port.take().change.map(|change| change.what)).collect();
        let names_drafts = |changed: &Changed| matches!(changed, Changed::Parts(parts) if parts.contains(&StatePart::Drafts));
        assert!(changes.iter().any(names_drafts), "{changes:?}");
        rig.core.snapshot().unsaved_drafts
    };
    assert_eq!(written(Err(disk_full(&[draft]))), named_ids(&[draft]));
    rig.core.flush_drafts();
    assert_eq!(written(Ok(true)), named_ids(&[]));
}

#[test]
fn only_a_write_that_works_lets_a_failed_one_warn_again() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let alert = || rig.core.snapshot().alert;
    let written = |result| {
        let one = "one".to_owned();
        let _ = rig
            .core
            .save_draft(None, id(ARIA), editor("editor"), None, one);
        rig.port.feed(Input::Draft(DraftAnswer::Written(result)));
        assert_eq!(rig.core.snapshot().drafts_waiting, 0);
    };
    let full = || Err(disk_full(&[]));
    written(full());
    let first = alert().expect("a warning");
    let warning = notice(Level::Warning, "the drafts are not saved: the disk is full");
    assert_eq!(first.notice, warning);

    let ask = rig.core.ask_draft(id(BRYN), editor("editor"), None);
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
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"), None);
    let step = DraftStep::Take {
        ask,
        world: id(ARIA),
        editor: editor("editor"),
        target: None,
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
            .save_draft(None, id(ARIA), editor("editor"), None, text.to_owned())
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
    let _ = rig.core.ask_draft(id(ARIA), editor("editor"), None);
    save(&over);
    assert_ne!(alert(), second);
}

#[test]
fn each_conversation_with_a_text_over_the_limit_gives_a_warning() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let alert = || rig.core.snapshot().alert.map(|alert| alert.id);
    let over = "a".repeat(DRAFT_MAX + 1);
    let save = |person: &str, text: &str| {
        let target = Some(DraftTarget::Persons(vec![person.to_owned()]));
        rig.core
            .save_draft(None, id(ARIA), editor("reply"), target, text.to_owned())
    };
    assert_eq!(save("Bob", &over), None);
    let first = alert();
    save("Joe", &over);
    let second = alert();
    assert_ne!(second, first);
    save("Joe", "one");
    save("bob", &over);
    assert_eq!(alert(), second);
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
    let warning = client.core.snapshot().alert.expect("a warning");
    assert_eq!(warning.notice.level, Level::Warning);
    let start = format!("the drafts are not saved: {}", path.display());
    let text = &warning.notice.text;
    assert!(text.starts_with(&start), "{text}");
    client.save(None, "one").await;
    client.core.flush_drafts();
    client.saved().await;
    let last = client.core.snapshot().alert.expect("a warning");
    assert_eq!(last.id, warning.id);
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

/// The outcome of each count of a step of the file, and each field of each event.
#[derive(Clone, Default)]
struct Events {
    outcomes: Arc<Mutex<Vec<String>>>,
    fields: Arc<Mutex<String>>,
}

impl Visit for Events {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "mu.draft.outcome" {
            self.outcomes.lock().unwrap().push(value.to_owned());
        }
        self.record_debug(field, &value);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write as _;
        writeln!(self.fields.lock().unwrap(), "{}={value:?}", field.name()).unwrap();
    }
}

impl<S: tracing::Subscriber> Layer<S> for Events {
    fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
        event.record(&mut self.clone());
    }
}

#[tokio::test]
async fn each_step_of_the_file_counts() {
    let events = Events::default();
    // The runtime of the test has one thread, so the driver sees the subscriber.
    let subscriber = tracing_subscriber::registry().with(events.clone());
    let _guard = tracing::subscriber::set_default(subscriber);
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    client.ask("editor").await;
    let draft = client.save(None, "a secret").await;
    set_mode(dir.path(), 0o500);
    client.save(None, "a secret").await;
    set_mode(dir.path(), 0o700);
    client.core.flush_drafts();
    client.saved().await;

    let another = mu_drafts::DraftStore::open(dir.path()).unwrap();
    let held = DraftId::generate();
    another
        .put(held, id(ARIA), &editor("editor"), None, "a secret", 1)
        .unwrap();
    client.list().await.unwrap();
    assert_eq!(client.pull(held, draft).await, Err(DraftRefusal::InUse));
    let gone = DraftId::generate();
    assert_eq!(client.pull(gone, draft).await, Err(DraftRefusal::Gone));
    client.delete(draft.unwrap(), "a secret").await.unwrap();
    let ok = "ok".to_owned();
    let mut outcomes = vec![ok; 8];
    outcomes[2] = "error".to_owned();
    assert_eq!(*events.outcomes.lock().unwrap(), outcomes);
    let fields = events.fields.lock().unwrap();
    assert!(!fields.contains("a secret"), "{fields}");
}

/// The answer of a file that gave `drafts` for a list.
fn listed(ask: DraftAsk, drafts: Vec<ListedDraft>) -> Input {
    let result = Ok(drafts);
    Input::Draft(DraftAnswer::Listed { ask, result })
}

#[tokio::test]
async fn a_list_holds_the_save_just_before_it() {
    let dir = data_dir();
    let free = free_draft(dir.path(), id(BRYN), "notes", "one");
    let another = mu_drafts::DraftStore::open(dir.path()).unwrap();
    another
        .put(
            DraftId::generate(),
            id(ARIA),
            &editor("say"),
            None,
            "two",
            2,
        )
        .unwrap();
    let mut client = Client::new(dir.path());
    let text = "three".to_owned();
    let own = client
        .core
        .save_draft(None, id(ARIA), editor("editor"), None, text);
    let drafts = client.list().await.unwrap();
    assert_eq!(
        drafts.last().map(|it| (it.id, it.world)),
        Some((free, id(BRYN)))
    );
    assert_eq!(drafts.first().map(|it| it.id), own);
    let holders: Vec<_> = drafts
        .iter()
        .map(|it| (it.text.as_str(), it.holder))
        .collect();
    assert_eq!(
        holders,
        [
            ("three", DraftHolder::ThisClient),
            ("two", DraftHolder::Another),
            ("one", DraftHolder::Nobody),
        ]
    );
}

#[test]
fn a_list_names_a_moved_world_by_its_new_id() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    rig.port
        .feed(Input::Listed(Ok(vec![support::listed(ARIA)])));
    rig.reset(0);
    let moved = support::listed_as(ARIA, other_id(ARIA));
    rig.port.feed(Input::Listed(Ok(vec![moved])));
    let ask = rig.core.list_drafts();
    let draft = |world| ListedDraft {
        target: None,
        id: DraftId::generate(),
        world,
        editor: editor("editor"),
        text: "one".to_owned(),
        changed_ms: 1,
        holder: DraftHolder::Nobody,
    };
    rig.port.feed(listed(ask, vec![draft(id(ARIA))]));
    let DraftReply::Listed { result, .. } = one(rig.core.take_drafts()) else {
        panic!("another answer");
    };
    assert_eq!(result.unwrap()[0].world, other_id(ARIA));
}

#[tokio::test]
async fn a_list_of_a_file_that_does_not_open() {
    let dir = data_dir();
    let path = dir.path().join("drafts.db");
    fs::write(&path, "not a database").unwrap();
    set_mode(&path, 0o600);
    let mut client = Client::new(dir.path());
    // The warning of the first ask does not stand for the one of the list.
    client.ask("editor").await;
    let reason = client.list().await.unwrap_err();
    let warning = format!("the drafts did not load: {reason}");
    assert_eq!(client.alert(), Some(notice(Level::Warning, &warning)));
}

#[test]
fn a_core_with_no_file_lists_pulls_and_deletes_nothing() {
    let rig = Rig::of(setup(None));
    let draft = DraftId::generate();
    let reason = || "this client has no file for the drafts".to_owned();
    let ask = rig.core.list_drafts();
    let result = Err(reason());
    assert_eq!(rig.core.take_drafts(), [DraftReply::Listed { ask, result }]);
    let ask = rig
        .core
        .pull_draft(draft, id(ARIA), editor("editor"), None, None);
    let result = Err(DraftRefusal::Failed(reason()));
    assert_eq!(rig.core.take_drafts(), [DraftReply::Pulled { ask, result }]);
    let ask = rig.core.delete_draft(draft, "one".to_owned());
    let result = Err(DraftRefusal::Failed(reason()));
    assert_eq!(
        rig.core.take_drafts(),
        [DraftReply::Deleted { ask, result }]
    );
    assert_eq!(rig.core.unsaved_draft(), None);
}

#[tokio::test]
async fn a_pull_from_another_world() {
    let dir = data_dir();
    let moved = free_draft(dir.path(), id(BRYN), "notes", "one");
    let mut client = Client::new(dir.path());
    let own = client.save(None, "two").await;
    let text = "one".to_owned();
    assert_eq!(client.pull(moved, own).await, Ok(Draft { id: moved, text }));
    let drafts = client.list().await.unwrap();
    let places: Vec<_> = drafts
        .iter()
        .map(|it| (it.id, it.world, it.editor.as_ref(), it.holder))
        .collect();
    assert_eq!(
        places,
        [
            (moved, id(ARIA), "editor", DraftHolder::ThisClient),
            (own.unwrap(), id(ARIA), "editor", DraftHolder::Nobody),
        ]
    );
    drop(client);
    wait_free(dir.path(), moved).await;
    let mut next = Client::new(dir.path());
    assert_eq!(next.ask("editor").await, [Some("one".to_owned())]);
}

/// Waits until no running client holds `draft`. A client frees its drafts on the thread of the file,
/// after its driver ended.
async fn wait_free(dir: &Path, draft: DraftId) {
    let mut store = mu_drafts::DraftStore::open(dir).unwrap();
    let mut is_free = || {
        let drafts = store.list().unwrap();
        let mut drafts = drafts.iter();
        drafts.any(|it| it.id == draft && it.holder == DraftHolder::Nobody)
    };
    while !is_free() {
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn a_pull_of_a_draft_that_is_in_use_or_gone() {
    let dir = data_dir();
    let another = mu_drafts::DraftStore::open(dir.path()).unwrap();
    let held = DraftId::generate();
    another
        .put(held, id(ARIA), &editor("editor"), None, "one", 1)
        .unwrap();
    let mut client = Client::new(dir.path());
    let own = client.save(None, "two").await;
    let before = rows(dir.path());
    assert_eq!(client.pull(held, own).await, Err(DraftRefusal::InUse));
    let warning = notice(Level::Warning, "another client uses this draft");
    assert_eq!(client.alert(), Some(warning));
    let gone = DraftId::generate();
    assert_eq!(client.pull(gone, own).await, Err(DraftRefusal::Gone));
    let warning = notice(Level::Warning, "this draft is gone");
    assert_eq!(client.alert(), Some(warning));
    assert_eq!(client.delete(held, "one").await, Err(DraftRefusal::InUse));
    assert_eq!(rows(dir.path()), before);
}

#[tokio::test]
async fn a_delete_of_a_draft_that_another_client_changed() {
    let dir = data_dir();
    let free = free_draft(dir.path(), id(ARIA), "notes", "one");
    let mut client = Client::new(dir.path());
    let free_one = ("one".to_owned(), DraftHolder::Nobody);
    assert_eq!(client.listed().await, [free_one]);
    let mut another = mu_drafts::DraftStore::open(dir.path()).unwrap();
    another.take(id(ARIA), &editor("notes"), None).unwrap();
    another
        .put(free, id(ARIA), &editor("notes"), None, "two", 2)
        .unwrap();
    drop(another);
    let refused = client.delete(free, "one").await;
    assert_eq!(refused, Err(DraftRefusal::Changed));
    let warning = notice(Level::Warning, "another client changed this draft");
    assert_eq!(client.alert(), Some(warning));
    let free_two = ("two".to_owned(), DraftHolder::Nobody);
    assert_eq!(client.listed().await, [free_two]);
}

#[tokio::test]
async fn a_pull_waits_for_the_save_of_the_text_that_it_leaves() {
    let dir = data_dir();
    let moved = free_draft(dir.path(), id(ARIA), "notes", "one");
    let mut client = Client::new(dir.path());
    // The first answer comes after the open of the file.
    client.ask("editor").await;
    set_mode(dir.path(), 0o500);
    let own = client.save(None, "two").await;
    let reason = client.core.unsaved_draft().expect("a reason");
    let refused = client.pull(moved, own).await;
    assert_eq!(refused, Err(DraftRefusal::Failed(reason.clone())));
    let warning = notice(Level::Warning, &format!("the draft did not move: {reason}"));
    assert_eq!(client.alert(), Some(warning));
    set_mode(dir.path(), 0o700);
    let kept = (moved.to_string(), "notes".to_owned(), "one".to_owned());
    assert_eq!(rows(dir.path()), [kept]);
    assert!(client.core.unsaved_draft().is_some());

    // The pull runs the failed save again, so the reason and its warning go.
    client.pull(moved, own).await.unwrap();
    assert_eq!(client.core.unsaved_draft(), None);
    let drafts = client.listed().await;
    let own = ("two".to_owned(), DraftHolder::Nobody);
    assert_eq!(drafts, [("one".to_owned(), DraftHolder::ThisClient), own]);
}

/// The file refuses only a new text, so the pull itself could work.
#[tokio::test]
async fn a_pull_does_not_leave_an_older_text() {
    let dir = data_dir();
    let moved = free_draft(dir.path(), id(ARIA), "notes", "one");
    let mut client = Client::new(dir.path());
    let own = client.save(None, "two").await;
    let conn = rusqlite::Connection::open(dir.path().join("drafts.db")).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER no_text BEFORE UPDATE OF text ON drafts
         BEGIN SELECT RAISE(ABORT, 'no new text'); END",
    )
    .unwrap();
    client.save(own, "two and more").await;
    let before = rows(dir.path());
    let refused = client.pull(moved, own).await;
    let reason = client.core.unsaved_draft().expect("a reason");
    assert!(reason.contains("no new text"), "{reason}");
    assert_eq!(refused, Err(DraftRefusal::Failed(reason)));
    assert_eq!(rows(dir.path()), before);
}

#[tokio::test]
async fn an_open_file_whose_reads_fail() {
    let dir = data_dir();
    for name in ["editor", "notes"] {
        free_draft(dir.path(), id(ARIA), name, "one");
    }
    let conn = rusqlite::Connection::open(dir.path().join("drafts.db")).unwrap();
    conn.execute("UPDATE drafts SET id = 'bad ' || editor", [])
        .unwrap();
    let mut client = Client::new(dir.path());
    assert_eq!(client.ask("editor").await, [None]);
    let first = client.core.snapshot().alert.expect("a warning");
    let text = &first.notice.text;
    assert!(text.starts_with("a stored draft did not load: "), "{text}");
    assert_eq!(client.ask("notes").await, [None]);
    let last = client.core.snapshot().alert.expect("a warning");
    assert_eq!(last.id, first.id);
}

#[tokio::test]
async fn a_pull_of_another_draft_repairs_a_save() {
    let dir = data_dir();
    let moved = free_draft(dir.path(), id(ARIA), "notes", "one");
    let mut client = Client::new(dir.path());
    client.ask("editor").await;
    set_mode(dir.path(), 0o500);
    client.save(None, "two").await;
    assert!(client.alert().is_some());
    set_mode(dir.path(), 0o700);
    client.pull(moved, None).await.unwrap();
    assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));
}

#[tokio::test]
async fn a_delete_takes_one_draft() {
    let dir = data_dir();
    let gone = free_draft(dir.path(), id(ARIA), "editor", "one");
    let kept = free_draft(dir.path(), id(ARIA), "editor", "two");
    let mut client = Client::new(dir.path());
    assert_eq!(client.delete(gone, "one").await, Ok(()));
    assert_eq!(rows(dir.path()), [row(Some(kept), "two")]);
}

#[tokio::test]
async fn a_delete_drops_the_failed_save_of_its_draft() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let draft = client.save(None, "one").await;
    set_mode(dir.path(), 0o500);
    client.save(draft, "two").await;
    set_mode(dir.path(), 0o700);
    client.delete(draft.unwrap(), "one").await.unwrap();
    assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));
    let other = client.save(None, "three").await;
    assert_eq!(rows(dir.path()), [row(other, "three")]);
}

/// The row has no holder, so no save of the draft can work. Then the client deletes the draft.
#[tokio::test]
async fn a_delete_of_a_draft_whose_save_cannot_work() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let draft = client.save(None, "one").await;
    let conn = rusqlite::Connection::open(dir.path().join("drafts.db")).unwrap();
    conn.execute("UPDATE drafts SET holder = NULL", []).unwrap();
    client.save(draft, "two").await;
    assert!(client.core.unsaved_draft().is_some());
    client.delete(draft.unwrap(), "one").await.unwrap();
    assert_eq!((client.core.unsaved_draft(), client.alert()), (None, None));
}

#[tokio::test]
async fn the_replies_come_in_the_order_of_the_asks() {
    let dir = data_dir();
    let free = free_draft(dir.path(), id(ARIA), "editor", "one");
    let mut client = Client::new(dir.path());
    let core = &client.core;
    let asks = [
        core.list_drafts(),
        core.ask_draft(id(ARIA), editor("editor"), None),
        core.pull_draft(free, id(BRYN), editor("editor"), None, None),
        core.delete_draft(free, "one".to_owned()),
        core.list_drafts(),
    ];
    client.until(|now| now.drafts_found == 5).await;
    let replies = client.core.take_drafts();
    let order: Vec<_> = replies
        .iter()
        .map(|reply| match reply {
            DraftReply::Listed { ask, result } => (*ask, result.is_ok()),
            DraftReply::Found { ask, draft } => (*ask, draft.is_some()),
            DraftReply::Pulled { ask, result } => (*ask, result.is_ok()),
            DraftReply::Deleted { ask, result } => (*ask, result.is_ok()),
        })
        .collect();
    assert_eq!(order, asks.map(|ask| (ask, true)));
}

#[test]
fn a_failed_read_has_its_own_warning_until_a_read_works() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let alert = || rig.core.snapshot().alert.expect("a warning");
    let found = |result| {
        let ask = rig.core.ask_draft(id(ARIA), editor("editor"), None);
        rig.port
            .feed(Input::Draft(DraftAnswer::Found { ask, result }));
    };
    let broken = || Err(ReadError::Failed("a bad row".to_owned()));
    let written = |result| rig.port.feed(Input::Draft(DraftAnswer::Written(result)));
    found(broken());
    let first = alert();
    let warning = notice(Level::Warning, "a stored draft did not load: a bad row");
    assert_eq!(first.notice, warning);

    // A save that works does not take the warning away, and a second failure is known.
    written(Ok(true));
    found(broken());
    assert_eq!(alert().id, first.id);
    assert_eq!(rig.core.unsaved_draft(), None);

    written(Err(disk_full(&[])));
    let full = notice(Level::Warning, "the drafts are not saved: the disk is full");
    assert_eq!(alert().notice, full);
    written(Ok(true));

    found(Ok(None));
    found(broken());
    assert_ne!(alert().id, first.id);
}

#[tokio::test]
async fn one_draft_fails_while_another_one_is_saved() {
    let dir = data_dir();
    let mut client = Client::new(dir.path());
    let notes = client
        .core
        .save_draft(None, id(ARIA), editor("notes"), None, "one".to_owned());
    client.saved().await;
    // The file refuses only the draft of `notes`, because no client holds it.
    let conn = rusqlite::Connection::open(dir.path().join("drafts.db")).unwrap();
    let hold = |holder: &str| {
        let sql = format!("UPDATE drafts SET holder = {holder} WHERE editor = 'notes'");
        assert_eq!(conn.execute(&sql, []).unwrap(), 1);
    };
    let own: String = conn
        .query_row("SELECT holder FROM drafts", [], |row| row.get("holder"))
        .unwrap();
    hold("NULL");
    let save = |client: &Client, text: &str| {
        client
            .core
            .save_draft(notes, id(ARIA), editor("notes"), None, text.to_owned())
    };
    save(&client, "two");
    client.saved().await;
    let warning = client.core.snapshot().alert.expect("a warning").id;
    let unsaved = |client: &Client| client.core.snapshot().unsaved_drafts;

    let own_draft = client.save(None, "three").await;
    assert_eq!(unsaved(&client), named_ids(&[notes]));
    save(&client, "four");
    client.saved().await;
    set_mode(dir.path(), 0o500);
    client.save(own_draft, "five").await;
    assert_eq!(unsaved(&client), named_ids(&[notes, own_draft]));
    let still = client.core.snapshot().alert.expect("a warning").id;
    assert_eq!(still, warning);

    set_mode(dir.path(), 0o700);
    hold(&format!("'{own}'"));
    client.core.flush_drafts();
    client.saved().await;
    assert_eq!(client.alert(), None);
    assert_eq!(unsaved(&client), named_ids(&[]));
    hold("NULL");
    save(&client, "six");
    client.saved().await;
    assert!(client.alert().is_some());
}

#[tokio::test]
async fn a_client_whose_file_does_not_open_names_only_a_text_that_is_left() {
    let dir = data_dir();
    let path = dir.path().join("drafts.db");
    fs::write(&path, "not a database").unwrap();
    set_mode(&path, 0o600);
    let mut client = Client::new(dir.path());
    client.ask("editor").await;
    client.core.flush_drafts();
    client.saved().await;
    assert_eq!(client.core.unsaved_draft(), None);
    let draft = client.save(None, "one").await;
    let reason = client.core.unsaved_draft().expect("a reason");
    assert!(reason.contains("drafts.db"), "{reason}");
    let unsaved = |client: &Client| client.core.snapshot().unsaved_drafts;
    assert_eq!(unsaved(&client), named_ids(&[draft]));
    client.save(draft, "").await;
    assert_eq!(client.core.unsaved_draft(), None);
    assert_eq!(unsaved(&client), named_ids(&[]));
}

#[test]
fn a_core_with_no_file_names_a_text_over_the_limit() {
    let rig = Rig::of(setup(None));
    let save = |draft, text: String| {
        rig.core
            .save_draft(draft, id(ARIA), editor("editor"), None, text)
    };
    let draft = save(None, "x".repeat(DRAFT_MAX + 1));
    assert!(draft.is_some());
    let reason = "this client has no file for the drafts".to_owned();
    assert_eq!(rig.core.unsaved_draft(), Some(reason));
    assert_eq!(rig.core.snapshot().unsaved_drafts, named_ids(&[draft]));
    assert_eq!(save(draft, String::new()), None);
    assert_eq!(rig.core.unsaved_draft(), None);
}

#[test]
fn a_save_after_the_file_did_not_open_fails_at_once() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let reason = "no database".to_owned();
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"), None);
    let result = Err(ReadError::NotOpen(reason.clone()));
    rig.port
        .feed(Input::Draft(DraftAnswer::Found { ask, result }));
    let save = |draft, text: &str| {
        let text = text.to_owned();
        rig.core
            .save_draft(draft, id(ARIA), editor("editor"), None, text)
    };
    let draft = save(None, "one");
    assert_eq!(rig.core.snapshot().unsaved_drafts, named_ids(&[draft]));
    assert_eq!(rig.core.unsaved_draft(), Some(reason));
    assert_eq!(save(draft, ""), None);
    assert_eq!(rig.core.snapshot().unsaved_drafts, named_ids(&[]));
}

#[test]
fn a_late_failure_of_one_draft_hides_no_other_one() {
    let rig = Rig::of(setup(Some(Path::new("/nowhere"))));
    let ask = rig.core.ask_draft(id(ARIA), editor("editor"), None);
    let save = |name, text: &str| {
        let text = text.to_owned();
        rig.core
            .save_draft(None, id(ARIA), editor(name), None, text)
    };
    let first = save("editor", "one");
    let result = Err(ReadError::NotOpen("no database".to_owned()));
    rig.port
        .feed(Input::Draft(DraftAnswer::Found { ask, result }));
    let second = save("notes", "two");
    let late = DraftAnswer::Written(Err(disk_full(&[first])));
    rig.port.feed(Input::Draft(late));
    let unsaved = rig.core.snapshot().unsaved_drafts;
    assert_eq!(unsaved, named_ids(&[first, second]));
}
