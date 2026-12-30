//! `DraftStore` on files of the test. Each open store is one running client.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Barrier;
use std::thread;

use mu_client::WorldId;
use mu_config::layout::BlockName;
use mu_drafts::{DRAFTS_FILE, Draft, DraftId, DraftStore, DraftsError, LOCKS_DIR};
use mu_identity::private_file::PrivateFileError;
use proptest::prelude::*;
use tempfile::TempDir;

const WORLD: &str = "01JG3ZK0A1B2C3D4E5F6G7H8J9";
const OTHER_WORLD: &str = "01JG3ZK0A1B2C3D4E5F6G7H8JA";

/// The directory of the process that [`hold_a_draft`] runs in.
const HOLD_IN: &str = "MU_DRAFTS_TEST_HOLD_IN";

fn world() -> WorldId {
    WorldId::parse(WORLD).unwrap()
}

fn editor(name: &str) -> BlockName {
    BlockName::new(name).unwrap()
}

fn data_dir() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    dir
}

/// Stores `text` for the editor `name` as a new draft.
fn put(store: &DraftStore, name: &str, text: &str, changed_ms: i64) -> DraftId {
    let id = DraftId::generate();
    store
        .put(id, world(), &editor(name), text, changed_ms)
        .unwrap();
    id
}

/// The text that `store` takes for the editor `name`.
fn take(store: &mut DraftStore, name: &str) -> Option<String> {
    let draft = store.take(world(), &editor(name)).unwrap();
    draft.map(|draft| draft.text)
}

/// The error of an open of the drafts in `dir`, which must not change the bytes of the file.
fn refused(dir: &Path) -> DraftsError {
    let path = dir.join(DRAFTS_FILE);
    let before = fs::read(&path).unwrap();
    let error = DraftStore::open(dir).unwrap_err();
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(error.to_string().contains(DRAFTS_FILE), "{error}");
    error
}

#[test]
fn a_new_file_is_private_and_names_a_world_by_its_id() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "one", 1);
    let path = dir.path().join(DRAFTS_FILE);
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.windows(WORLD.len()).any(|it| it == WORLD.as_bytes()));
}

#[test]
fn a_put_with_a_known_id_replaces_the_text() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "editor", "one", 1);
    store.put(id, world(), &editor("editor"), "two", 2).unwrap();
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    let text = "two".to_owned();
    assert_eq!(
        next.take(world(), &editor("editor")).unwrap(),
        Some(Draft { id, text })
    );
    assert_eq!(take(&mut next, "editor"), None);
}

#[test]
fn a_put_moves_a_draft_to_another_editor_and_world() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "notes", "one", 1);
    let other = WorldId::parse(OTHER_WORLD).unwrap();
    store.put(id, other, &editor("log"), "one", 2).unwrap();
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut next, "notes"), None);
    let moved = next.take(other, &editor("log")).unwrap();
    assert_eq!(moved.map(|draft| draft.id), Some(id));
}

#[test]
fn an_ended_draft_is_gone() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "editor", "one", 1);
    assert!(store.end(id).unwrap());
    assert!(!store.end(id).unwrap());
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut next, "editor"), None);
}

#[test]
fn a_file_that_others_can_read() {
    let dir = data_dir();
    drop(DraftStore::open(dir.path()).unwrap());
    let path = dir.path().join(DRAFTS_FILE);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    refused(dir.path());
}

#[test]
fn a_foreign_file_keeps_its_bytes() {
    let dir = data_dir();
    let path = dir.path().join(DRAFTS_FILE);
    fs::write(&path, "not a database").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let error = refused(dir.path());
    assert!(matches!(
        error,
        DraftsError::File(PrivateFileError::OtherKind(_))
    ));
}

#[test]
fn a_file_of_a_later_format() {
    let dir = data_dir();
    drop(DraftStore::open(dir.path()).unwrap());
    let conn = rusqlite::Connection::open(dir.path().join(DRAFTS_FILE)).unwrap();
    conn.pragma_update(None, "user_version", 1000).unwrap();
    drop(conn);
    let error = refused(dir.path());
    assert!(matches!(
        error,
        DraftsError::File(PrivateFileError::Later { found: 1000, .. })
    ));
}

#[test]
fn a_file_of_the_format_1() {
    let dir = data_dir();
    let path = dir.path().join(DRAFTS_FILE);
    fs::write(&path, include_bytes!("data/drafts-format-1.db")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let mut store = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut store, "editor").as_deref(), Some("one\ntwo"));
}

#[test]
fn the_newest_free_draft_comes_first_and_the_older_one_waits() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "two", 2);
    put(&store, "editor", "one", 1);
    drop(store);
    let mut first = DraftStore::open(dir.path()).unwrap();
    let mut second = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut first, "editor").as_deref(), Some("two"));
    assert_eq!(take(&mut second, "editor").as_deref(), Some("one"));
}

#[test]
fn of_two_drafts_with_one_time_the_higher_id_comes_first() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let mut ids = [(); 2].map(|()| put(&store, "editor", "one", 1));
    ids.sort_by_key(ToString::to_string);
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    let taken = next.take(world(), &editor("editor")).unwrap().unwrap();
    assert_eq!(taken.id, ids[1]);
}

#[test]
fn a_draft_of_another_editor_stays_free() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    put(&store, "notes", "two", 1);
    drop(store);
    let mut first = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut first, "editor"), None);
    let mut second = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut second, "notes").as_deref(), Some("two"));
}

#[test]
fn a_held_draft_stays() {
    let dir = data_dir();
    let holder = DraftStore::open(dir.path()).unwrap();
    let id = put(&holder, "editor", "one", 1);
    let mut other = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut other, "editor"), None);
    assert!(!other.end(id).unwrap());
    let error = other
        .put(id, world(), &editor("editor"), "two", 2)
        .unwrap_err();
    assert!(matches!(error, DraftsError::Held(_)), "{error}");
    drop(holder);
    assert_eq!(take(&mut other, "editor").as_deref(), Some("one"));
}

#[test]
fn two_stores_never_take_one_draft() {
    let dir = data_dir();
    let mut stores = [(); 2].map(|()| DraftStore::open(dir.path()).unwrap());
    for run in 0..50 {
        let seed = DraftStore::open(dir.path()).unwrap();
        put(&seed, "editor", "one", run);
        drop(seed);
        let start = Barrier::new(2);
        let taken = thread::scope(|scope| {
            let takes = stores.each_mut().map(|store| {
                scope.spawn(|| {
                    start.wait();
                    take(store, "editor")
                })
            });
            takes.map(|take| take.join().unwrap())
        });
        assert_eq!(taken.iter().flatten().count(), 1, "run {run}");
    }
}

/// Holds a draft until the end of the process. [`a_draft_is_free_after_a_kill`] runs it as a
/// process of its own.
#[test]
#[ignore = "the process that another test kills"]
fn hold_a_draft() {
    let Some(dir) = std::env::var_os(HOLD_IN) else {
        return;
    };
    let store = DraftStore::open(Path::new(&dir)).unwrap();
    put(&store, "editor", "one", 1);
    println!("\nheld");
    // The input ends only with the process that started this one.
    std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
}

#[test]
fn a_draft_is_free_after_a_kill() {
    let dir = data_dir();
    let mut holder = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "hold_a_draft", "--ignored", "--nocapture"])
        .env(HOLD_IN, dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(holder.stdout.take().unwrap()).lines();
    assert!(lines.any(|line| line.unwrap() == "held"));
    let mut store = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut store, "editor"), None);

    holder.kill().unwrap();
    holder.wait().unwrap();
    assert_eq!(take(&mut store, "editor").as_deref(), Some("one"));
}

#[test]
fn an_open_deletes_the_lock_file_of_each_ended_client() {
    let dir = data_dir();
    drop(DraftStore::open(dir.path()).unwrap());
    let _runs = DraftStore::open(dir.path()).unwrap();
    let _opens = DraftStore::open(dir.path()).unwrap();
    let locks = fs::read_dir(dir.path().join(LOCKS_DIR)).unwrap();
    assert_eq!(locks.count(), 2);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn a_text_comes_back_as_it_was(text in any::<String>().prop_filter("no text", |it| !it.is_empty())) {
        let dir = data_dir();
        let store = DraftStore::open(dir.path()).unwrap();
        put(&store, "editor", &text, 1);
        drop(store);
        let mut next = DraftStore::open(dir.path()).unwrap();
        prop_assert_eq!(take(&mut next, "editor"), Some(text));
    }
}

/// Runs `sql` on the file in `dir`, as a program that is no client does.
fn change(dir: &Path, sql: &str) {
    let conn = rusqlite::Connection::open(dir.join(DRAFTS_FILE)).unwrap();
    assert_eq!(conn.execute(sql, []).unwrap(), 1);
}

#[test]
fn a_holder_that_is_no_id_of_a_run_holds_nothing() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "editor", "one", 1);
    let outside = dir.path().join("outside");
    fs::write(&outside, "").unwrap();
    let _held = mu_config::lock::lock_file(&outside).unwrap();
    change(dir.path(), "UPDATE drafts SET holder = '../outside'");
    let draft = store.take(world(), &editor("editor")).unwrap();
    assert_eq!(draft.map(|draft| draft.id), Some(id));
}

#[test]
fn a_draft_with_a_wrong_id_gets_no_holder() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "one", 1);
    change(dir.path(), "UPDATE drafts SET id = 'wrong', holder = NULL");
    let error = store.take(world(), &editor("editor")).unwrap_err();
    assert!(matches!(error, DraftsError::WrongId(_)), "{error}");
    // The row still has no holder, so this finds it.
    change(
        dir.path(),
        "UPDATE drafts SET holder = 'none' WHERE holder IS NULL",
    );
}
