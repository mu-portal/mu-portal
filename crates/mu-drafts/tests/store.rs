//! `DraftStore` on files of the test. Each open store is one running client.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead as _, BufReader, Read as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Barrier;
use std::thread;

use mu_client::WorldId;
use mu_config::layout::BlockName;
use mu_drafts::{
    DRAFTS_FILE, Draft, DraftHolder, DraftId, DraftStore, DraftTarget, DraftsError, LOCKS_DIR,
    ListedDraft, TakeError,
};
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
        .put(id, world(), &editor(name), None, text, changed_ms)
        .unwrap();
    id
}

/// The text that `store` takes for the editor `name`.
fn take(store: &mut DraftStore, name: &str) -> Option<String> {
    let draft = store.take(world(), &editor(name), None).unwrap();
    draft.map(|draft| draft.text)
}

/// Pulls the draft `id` into the editor `editor`, which held the draft `leave`.
fn pull(
    store: &mut DraftStore,
    id: DraftId,
    leave: Option<DraftId>,
    now_ms: i64,
) -> Result<Draft, TakeError> {
    store.pull(id, world(), &editor("editor"), None, leave, now_ms)
}

/// The text and the holder of each draft, as `store` lists them.
fn listed(store: &mut DraftStore) -> Vec<(String, DraftHolder)> {
    let drafts = store.list().unwrap();
    drafts.into_iter().map(|it| (it.text, it.holder)).collect()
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
    store
        .put(id, world(), &editor("editor"), None, "two", 2)
        .unwrap();
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    let text = "two".to_owned();
    assert_eq!(
        next.take(world(), &editor("editor"), None).unwrap(),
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
    store
        .put(id, other, &editor("log"), None, "one", 2)
        .unwrap();
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    assert_eq!(take(&mut next, "notes"), None);
    let moved = next.take(other, &editor("log"), None).unwrap();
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
fn a_draft_goes_only_to_its_target() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let persons = |names: &str| DraftTarget::Persons(names.split(' ').map(str::to_owned).collect());
    let targets = [
        (None, "plain"),
        (Some(DraftTarget::Missing), "no target"),
        (Some(DraftTarget::Persons(Vec::new())), "all"),
        (Some(persons("Al Bo")), "two"),
    ];
    for (changed_ms, (target, text)) in (1..).zip(&targets) {
        let id = DraftId::generate();
        store
            .put(
                id,
                world(),
                &editor("reply"),
                target.as_ref(),
                text,
                changed_ms,
            )
            .unwrap();
    }
    drop(store);
    let mut next = DraftStore::open(dir.path()).unwrap();
    let mut take = |target: Option<&DraftTarget>| {
        let draft = next.take(world(), &editor("reply"), target).unwrap();
        draft.map(|draft| draft.text)
    };
    assert_eq!(take(Some(&persons("bo AL"))).as_deref(), Some("two"));
    assert_eq!(take(Some(&persons("Al"))), None);
    for (target, text) in &targets[..3] {
        assert_eq!(take(target.as_ref()).as_deref(), Some(*text));
    }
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
    let taken = next
        .take(world(), &editor("editor"), None)
        .unwrap()
        .unwrap();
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
        .put(id, world(), &editor("editor"), None, "two", 2)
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
    let draft = store.take(world(), &editor("editor"), None).unwrap();
    assert_eq!(draft.map(|draft| draft.id), Some(id));
}

#[test]
fn a_draft_with_a_wrong_id_gets_no_holder() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "one", 1);
    change(dir.path(), "UPDATE drafts SET id = 'wrong', holder = NULL");
    let error = store.take(world(), &editor("editor"), None).unwrap_err();
    assert!(matches!(error, DraftsError::WrongId { .. }), "{error}");
    // The row still has no holder, so this finds it.
    change(
        dir.path(),
        "UPDATE drafts SET holder = 'none' WHERE holder IS NULL",
    );
}

#[test]
fn a_list_holds_each_draft_with_its_place_and_its_holder() {
    let dir = data_dir();
    let ended = DraftStore::open(dir.path()).unwrap();
    put(&ended, "notes", "free", 3);
    drop(ended);
    let another = DraftStore::open(dir.path()).unwrap();
    put(&another, "editor", "held", 1);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let id = DraftId::generate();
    let other = WorldId::parse(OTHER_WORLD).unwrap();
    store
        .put(id, other, &editor("say"), None, "own\ntwo", 2)
        .unwrap();

    let drafts = store.list().unwrap();
    assert_eq!(
        drafts[1],
        ListedDraft {
            target: None,
            id,
            world: other,
            editor: editor("say"),
            text: "own\ntwo".to_owned(),
            changed_ms: 2,
            holder: DraftHolder::ThisClient,
        }
    );
    assert_eq!(
        listed(&mut store),
        [
            ("free".to_owned(), DraftHolder::Nobody),
            ("own\ntwo".to_owned(), DraftHolder::ThisClient),
            ("held".to_owned(), DraftHolder::Another),
        ]
    );
}

#[test]
fn a_list_of_a_file_of_the_format_1() {
    let dir = data_dir();
    let path = dir.path().join(DRAFTS_FILE);
    fs::write(&path, include_bytes!("data/drafts-format-1.db")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let drafts = store.list().unwrap();
    assert_eq!(drafts.len(), 1);
    let draft = pull(&mut store, drafts[0].id, None, 1).unwrap();
    assert_eq!(draft.text, "one\ntwo");
}

#[test]
fn a_list_of_drafts_with_one_time_starts_with_the_higher_id() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let mut ids = [(); 3].map(|()| put(&store, "editor", "one", 1));
    ids.sort_by_key(ToString::to_string);
    ids.reverse();
    let drafts = store.list().unwrap();
    assert_eq!(drafts.iter().map(|it| it.id).collect::<Vec<_>>(), ids);
}

#[test]
fn a_draft_with_a_wrong_place_fails_the_list() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "editor", "one", 1);
    change(dir.path(), "UPDATE drafts SET editor = 'No Name'");
    let error = store.list().unwrap_err();
    assert!(
        matches!(error, DraftsError::WrongEditor { draft, .. } if draft == id),
        "{error}"
    );
    change(dir.path(), "UPDATE drafts SET world_id = 'wrong'");
    let error = store.list().unwrap_err();
    assert!(
        matches!(error, DraftsError::WrongWorld { draft, .. } if draft == id),
        "{error}"
    );
}

#[test]
fn an_id_in_lower_case_is_no_id_of_a_draft() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "one", 1);
    change(dir.path(), "UPDATE drafts SET id = lower(id)");
    let error = store.list().unwrap_err();
    assert!(matches!(error, DraftsError::WrongId { .. }), "{error}");
}

#[test]
fn a_put_of_a_draft_that_a_pull_left() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let left = put(&store, "editor", "one", 1);
    let moved = put(&store, "notes", "two", 2);
    pull(&mut store, moved, Some(left), 3).unwrap();
    let error = store
        .put(left, world(), &editor("editor"), None, "three", 4)
        .unwrap_err();
    assert!(matches!(error, DraftsError::NotHeld(_)), "{error}");
}

#[test]
fn a_pull_beside_a_draft_with_the_largest_time() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    put(&store, "editor", "one", i64::MAX);
    let moved = put(&store, "notes", "two", 1);
    pull(&mut store, moved, None, 2).unwrap();
    assert_eq!(store.list().unwrap()[1].changed_ms, i64::MAX);
}

#[test]
fn a_pull_moves_a_free_draft_and_keeps_its_id() {
    let dir = data_dir();
    let ended = DraftStore::open(dir.path()).unwrap();
    let id = DraftId::generate();
    let other = WorldId::parse(OTHER_WORLD).unwrap();
    ended
        .put(id, other, &editor("notes"), None, "one", 5)
        .unwrap();
    drop(ended);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let text = "one".to_owned();
    assert_eq!(pull(&mut store, id, None, 7).unwrap(), Draft { id, text });
    let draft = store.list().unwrap().remove(0);
    assert_eq!((draft.id, draft.world), (id, world()));
    assert_eq!((draft.editor, draft.changed_ms), (editor("editor"), 7));
    assert_eq!(draft.holder, DraftHolder::ThisClient);
}

#[test]
fn a_pull_frees_the_draft_that_the_editor_held() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let moved = put(&store, "notes", "two", 1);
    let leave = put(&store, "editor", "one", 2);
    pull(&mut store, moved, Some(leave), 3).unwrap();
    assert_eq!(
        listed(&mut store),
        [
            ("two".to_owned(), DraftHolder::ThisClient),
            ("one".to_owned(), DraftHolder::Nobody),
        ]
    );
}

/// The draft that the next client takes after `store` pulled `id` at `now_ms` and saved it again
/// at `saved_ms`.
fn taken_after_a_pull(
    dir: &Path,
    mut store: DraftStore,
    [id, leave]: [DraftId; 2],
    [now_ms, saved_ms]: [i64; 2],
) -> DraftId {
    pull(&mut store, id, Some(leave), now_ms).unwrap();
    store
        .put(id, world(), &editor("editor"), None, "two", saved_ms)
        .unwrap();
    drop(store);
    let mut next = DraftStore::open(dir).unwrap();
    next.take(world(), &editor("editor"), None)
        .unwrap()
        .unwrap()
        .id
}

#[test]
fn a_pulled_draft_is_the_newest_after_a_clock_that_went_back() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let ids = [
        put(&store, "notes", "two", 1),
        put(&store, "editor", "one", 100),
    ];
    assert_eq!(taken_after_a_pull(dir.path(), store, ids, [50, 40]), ids[0]);
}

#[test]
fn a_pulled_draft_is_newer_than_a_draft_of_the_same_millisecond() {
    let dir = data_dir();
    let store = DraftStore::open(dir.path()).unwrap();
    let mut ids = [DraftId::generate(), DraftId::generate()];
    ids.sort_by_key(ToString::to_string);
    let [id, leave] = ids;
    store
        .put(id, world(), &editor("notes"), None, "two", 1)
        .unwrap();
    store
        .put(leave, world(), &editor("editor"), None, "one", 5)
        .unwrap();
    assert_eq!(taken_after_a_pull(dir.path(), store, ids, [5, 5]), id);
}

#[test]
fn a_pull_and_a_remove_leave_a_held_draft() {
    let dir = data_dir();
    let mut holder = DraftStore::open(dir.path()).unwrap();
    let id = put(&holder, "editor", "one", 1);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let before = holder.list().unwrap();
    let error = pull(&mut store, id, None, 2).unwrap_err();
    assert!(matches!(error, TakeError::InUse), "{error}");
    let error = store.remove(id, "one").unwrap_err();
    assert!(matches!(error, TakeError::InUse), "{error}");
    assert_eq!(holder.list().unwrap(), before);
}

#[test]
fn a_pull_that_fails_changes_nothing() {
    let dir = data_dir();
    let another = DraftStore::open(dir.path()).unwrap();
    let held = put(&another, "editor", "held", 1);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let own = put(&store, "editor", "one", 2);
    let moved = put(&store, "notes", "two", 3);
    let gone = DraftId::generate();
    let before = store.list().unwrap();
    for (id, leave) in [(held, own), (gone, own), (moved, held), (moved, gone)] {
        let error = pull(&mut store, id, Some(leave), 4).unwrap_err();
        let is_right = match error {
            TakeError::InUse => id == held,
            TakeError::Gone => id == gone,
            TakeError::Failed(DraftsError::NotHeld(_)) => id == moved,
            TakeError::Changed | TakeError::OtherTarget(_) | TakeError::Failed(_) => false,
        };
        assert!(is_right, "{id} {leave}");
        assert_eq!(store.list().unwrap(), before);
    }
}

#[test]
fn a_remove_takes_a_free_draft_and_a_draft_of_this_client() {
    let dir = data_dir();
    let ended = DraftStore::open(dir.path()).unwrap();
    let free = put(&ended, "editor", "one", 1);
    drop(ended);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let own = put(&store, "editor", "two", 2);
    put(&store, "editor", "three", 3);
    store.remove(free, "one").unwrap();
    store.remove(own, "two").unwrap();
    assert!(matches!(store.remove(own, "two"), Err(TakeError::Gone)));
    assert_eq!(
        listed(&mut store),
        [("three".to_owned(), DraftHolder::ThisClient)]
    );
}

#[test]
fn a_remove_leaves_a_free_draft_that_changed() {
    let dir = data_dir();
    let ended = DraftStore::open(dir.path()).unwrap();
    let id = put(&ended, "editor", "two", 1);
    drop(ended);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let error = store.remove(id, "one").unwrap_err();
    assert!(matches!(error, TakeError::Changed), "{error}");
    assert_eq!(
        listed(&mut store),
        [("two".to_owned(), DraftHolder::Nobody)]
    );
}

#[test]
fn a_remove_of_an_own_draft_that_changed() {
    let dir = data_dir();
    let mut store = DraftStore::open(dir.path()).unwrap();
    let id = put(&store, "editor", "two", 1);
    store.remove(id, "one").unwrap();
    assert_eq!(listed(&mut store), []);
}

#[test]
fn two_stores_never_pull_one_draft() {
    let dir = data_dir();
    let mut stores = [(); 2].map(|()| DraftStore::open(dir.path()).unwrap());
    for run in 0..50 {
        let seed = DraftStore::open(dir.path()).unwrap();
        let id = put(&seed, "editor", "one", run);
        drop(seed);
        let start = Barrier::new(2);
        let pulled = thread::scope(|scope| {
            let pulls = stores.each_mut().map(|store| {
                scope.spawn(|| {
                    start.wait();
                    pull(store, id, None, run)
                })
            });
            pulls.map(|pull| pull.join().unwrap())
        });
        let in_use = |it: &Result<_, _>| matches!(it, Err(TakeError::InUse));
        assert_eq!(
            pulled.iter().filter(|it| it.is_ok()).count(),
            1,
            "run {run}"
        );
        assert_eq!(
            pulled.iter().filter(|it| in_use(it)).count(),
            1,
            "run {run}"
        );
    }
}

/// A step of one of two clients. A number picks a draft out of the known ones.
#[derive(Clone, Debug)]
enum Step {
    New(String),
    Put(usize, String),
    Pull(usize, Option<usize>),
    /// With the text that the list showed, or with none for the text of now.
    Remove(usize, Option<String>),
    End(usize),
}

fn step() -> impl Strategy<Value = Step> {
    let draft = 0..6_usize;
    prop_oneof![
        "[a-z]{1,3}".prop_map(Step::New),
        (draft.clone(), "[a-z]{1,3}").prop_map(|(at, text)| Step::Put(at, text)),
        (draft.clone(), proptest::option::of(draft.clone()))
            .prop_map(|(at, leave)| Step::Pull(at, leave)),
        (draft.clone(), proptest::option::of("[a-z]{1,3}"))
            .prop_map(|(at, shown)| Step::Remove(at, shown)),
        draft.prop_map(Step::End),
    ]
}

/// Runs `step` on `store`, and makes the change of the file that it must make in `texts`.
fn run(
    store: &mut DraftStore,
    step: Step,
    now_ms: i64,
    ids: &mut Vec<DraftId>,
    texts: &mut BTreeMap<String, String>,
) {
    let known = |at: usize| ids.get(at % ids.len().max(1)).copied();
    match step {
        Step::New(text) => {
            let id = put(store, "editor", &text, now_ms);
            texts.insert(id.to_string(), text);
            ids.push(id);
        }
        Step::Put(at, text) => {
            let Some(id) = known(at) else { return };
            if store
                .put(id, world(), &editor("notes"), None, &text, now_ms)
                .is_ok()
            {
                texts.insert(id.to_string(), text);
            }
        }
        Step::Pull(at, leave) => {
            let Some(id) = known(at) else { return };
            if let Ok(draft) = pull(store, id, leave.and_then(known), now_ms) {
                assert_eq!(texts.get(&id.to_string()), Some(&draft.text));
            }
        }
        Step::Remove(at, shown) => {
            let Some(id) = known(at) else { return };
            let now = store.list().unwrap().into_iter().find(|it| it.id == id);
            let text = now.as_ref().map_or_default(|it| it.text.clone());
            let shown = shown.unwrap_or(text);
            if store.remove(id, &shown).is_ok() {
                let now = now.expect("the draft");
                assert!(now.holder == DraftHolder::ThisClient || now.text == shown);
                assert!(texts.remove(&id.to_string()).is_some());
            }
        }
        Step::End(at) => {
            let Some(id) = known(at) else { return };
            if store.end(id).unwrap() {
                assert!(texts.remove(&id.to_string()).is_some());
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn no_step_loses_another_text(
        steps in proptest::collection::vec((0..2_usize, step()), 1..30),
    ) {
        let dir = data_dir();
        let mut stores = [(); 2].map(|()| DraftStore::open(dir.path()).unwrap());
        let mut ids = Vec::new();
        let mut texts = BTreeMap::new();
        for (now_ms, (client, step)) in (0..).zip(steps) {
            run(&mut stores[client], step, now_ms, &mut ids, &mut texts);
            let drafts = stores[0].list().unwrap();
            let found: BTreeMap<_, _> =
                drafts.into_iter().map(|it| (it.id.to_string(), it.text)).collect();
            prop_assert_eq!(&found, &texts);
        }
    }
}

#[test]
fn a_pull_refuses_a_draft_of_another_target() {
    let dir = data_dir();
    let ended = DraftStore::open(dir.path()).unwrap();
    let id = DraftId::generate();
    let bob = DraftTarget::Persons(vec!["Bob".to_owned()]);
    ended
        .put(id, world(), &editor("reply"), Some(&bob), "hello", 5)
        .unwrap();
    drop(ended);
    let mut store = DraftStore::open(dir.path()).unwrap();
    let refusal = pull(&mut store, id, None, 7).unwrap_err();
    assert!(matches!(&refusal, TakeError::OtherTarget(target) if *target == bob));
    let draft = store.list().unwrap().remove(0);
    assert_eq!((draft.editor, draft.target), (editor("reply"), Some(bob)));
}
