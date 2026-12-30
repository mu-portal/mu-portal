//! The watcher of the scripts: a change under `scripts/` of the configuration directory starts a
//! pass that swaps the changed scripts of each applied world.

use std::os::unix::fs::MetadataExt as _;
use std::path::{Component, Path};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use mu_core::Portal;
use mu_identity::private_file::current_uid;
use notify::{EventKindMask, RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{
    Config, DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer_opt,
};
use tokio::sync::{Notify, watch};

use crate::store::Store;

/// The directory of the scripts, under the configuration directory.
const SCRIPTS: &str = "scripts";

/// The time with no change of a path before the watcher reports it.
const WAIT: Duration = Duration::from_millis(300);

/// Starts the watcher of the scripts of the directory of `store`, if it has one. A change under
/// `scripts/`, a rescan or an error of the watch starts a pass of [`Store::apply_scripts`] in
/// `portal`, in a task of its own, so a pass that panics leaves the watcher on. The watcher
/// stops at the first `true` of `stop`. If the watch cannot start, the server writes one
/// warning and serves with no watcher.
pub(crate) fn start(store: Arc<Store>, portal: Portal, mut stop: watch::Receiver<bool>) {
    let Some(dir) = store.root().map(Path::to_path_buf) else {
        return;
    };
    let wake = Arc::new(Notify::new());
    let debouncer = match watcher(&dir, Arc::clone(&wake)) {
        Ok(debouncer) => debouncer,
        Err(error) => {
            tracing::warn!(
                "{}: the watcher of the scripts cannot start: {error}",
                dir.display()
            );
            return;
        }
    };
    tokio::spawn(async move {
        // The drop of the debouncer stops the watch.
        let _debouncer = debouncer;
        loop {
            tokio::select! {
                biased;
                // A closed channel ends the watcher too.
                () = async { drop(stop.wait_for(|stopping| *stopping).await) } => break,
                () = wake.notified() => {
                    let (store, portal) = (Arc::clone(&store), portal.clone());
                    let pass = tokio::spawn(async move { store.apply_scripts(&portal).await });
                    if let Err(error) = pass.await {
                        tracing::error!("{}: the pass of the scripts failed: {error}", dir.display());
                    }
                }
            }
        }
    });
}

/// A recursive watch of the canonical path of `dir`, which does not follow a link under it. The
/// watch is on `dir`, not on `scripts/`, so a `scripts/` that is made or replaced later is
/// seen. A batch that holds a path under `scripts/`, a batch that says the system missed
/// changes, or an error wakes `wake`. A pass reads the whole directory, so the wakes of several
/// batches can make one pass.
///
/// A pass puts a saved script on the open sessions, and `mu config reload` needs the private socket
/// for that. So the watch does not start if another user can write `dir` or its `scripts/`. The
/// check runs one time, and it does not read the directories under `scripts/`.
fn watcher(dir: &Path, wake: Arc<Notify>) -> notify::Result<Debouncer<RecommendedWatcher>> {
    let root = dir.canonicalize().map_err(notify::Error::io)?;
    only_owner_writes(&root)?;
    // A missing `scripts/` passes, because only the owner of `root` can make it later.
    match only_owner_writes(&root.join(SCRIPTS)) {
        Err(error) if is_missing(&error) => {}
        checked => checked?,
    }
    let shown = dir.to_path_buf();
    let watched = root.clone();
    let config = Config::default().with_timeout(WAIT).with_notify_config(
        notify::Config::default()
            .with_event_kinds(EventKindMask::CORE)
            .with_follow_symlinks(false),
    );
    let mut debouncer = new_debouncer_opt(
        config,
        move |result: DebounceEventResult| match result {
            Ok(DebouncedEventBatch::Events(events)) => {
                if events
                    .iter()
                    .any(|event| starts_pass(&watched, &event.path))
                {
                    wake.notify_one();
                }
            }
            // A rescan, or a batch of a later version. A pass swaps nothing for a world whose
            // scripts did not change, and skips scripts that did not load at the last try.
            Ok(_) => wake.notify_one(),
            Err(error) => {
                tracing::warn!(
                    "{}: the watcher of the scripts: {error}; it can miss a change, so run `mu config reload` after a save",
                    shown.display()
                );
                wake.notify_one();
            }
        },
    )?;
    debouncer.watcher().watch(&root, RecursiveMode::Recursive)?;
    Ok(debouncer)
}

fn is_missing(error: &notify::Error) -> bool {
    matches!(&error.kind, notify::ErrorKind::Io(error) if error.kind() == io::ErrorKind::NotFound)
}

/// Refuses the directory `dir` if a user other than the one of this process and root can write it.
fn only_owner_writes(dir: &Path) -> notify::Result<()> {
    let metadata = fs::metadata(dir).map_err(notify::Error::io)?;
    match refusal(metadata.uid(), metadata.mode(), current_uid()) {
        Some(reason) => Err(notify::Error::generic(&format!(
            "{} {reason}",
            dir.display()
        ))),
        None => Ok(()),
    }
}

/// Why a directory of the user `owner` with `mode` is not safe for a process of the user `own`.
fn refusal(owner: u32, mode: u32, own: u32) -> Option<String> {
    if owner != own && owner != 0 {
        return Some(format!("belongs to the user {owner}"));
    }
    (mode & 0o022 != 0).then(|| {
        format!(
            "has the mode {:04o}, so other users can write scripts; take that right away with `chmod go-w`",
            mode & 0o7777
        )
    })
}

/// True if a change of `path` starts a pass: `path` is `scripts/` of `root`, or under it. `root`
/// is the canonical path of the configuration directory, which the watch got. The name of the
/// file does not count, so the temporary file of an editor starts a pass too.
fn starts_pass(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .ok()
        .and_then(|rest| rest.components().next())
        .is_some_and(|first| first == Component::Normal(SCRIPTS.as_ref()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use proptest::prelude::*;

    use super::*;

    fn root() -> PathBuf {
        PathBuf::from("/home/ana/.config/mu")
    }

    #[test]
    fn the_directories_that_the_watcher_refuses() {
        let refused = |owner, mode| refusal(owner, mode, 501).is_some();
        assert_eq!(
            [
                refused(501, 0o40700),
                refused(501, 0o40755),
                refused(0, 0o40755),
                refused(502, 0o40755),
                refused(501, 0o40775),
                refused(501, 0o40757),
                refused(0, 0o41777),
            ],
            [false, false, false, true, true, true, true]
        );
    }

    #[test]
    fn the_paths_that_start_a_pass() {
        let paths = [
            "characters/alpha/aria.toml",
            "global.toml",
            "server.toml",
            "clients/default.toml",
            "scripts/global/a.lua",
            "scripts/characters/alpha/aria/b.lua",
            "scripts/global/.a.lua.swp",
        ];
        let starting: Vec<&str> = paths
            .into_iter()
            .filter(|path| starts_pass(&root(), &root().join(path)))
            .collect();
        assert_eq!(
            starting,
            [
                "scripts/global/a.lua",
                "scripts/characters/alpha/aria/b.lua",
                "scripts/global/.a.lua.swp",
            ]
        );
    }

    /// One part of a path: a name of the configuration directory, or another name.
    fn part() -> impl Strategy<Value = String> {
        prop_oneof![
            Just(SCRIPTS.to_owned()),
            Just("characters".to_owned()),
            Just("clients".to_owned()),
            Just("mu".to_owned()),
            "[a-z~_-][a-z.~_-]{0,7}",
        ]
    }

    fn parts() -> impl Strategy<Value = Vec<String>> {
        proptest::collection::vec(part(), 0..5)
    }

    fn joined(base: PathBuf, parts: &[String]) -> PathBuf {
        parts.iter().fold(base, |path, part| path.join(part))
    }

    proptest! {
        #[test]
        fn a_path_under_the_scripts_starts_a_pass(rest in parts()) {
            let path = joined(root().join(SCRIPTS), &rest);
            prop_assert!(starts_pass(&root(), &path));
        }

        #[test]
        fn another_path_of_the_directory_starts_no_pass(first in part(), rest in parts()) {
            prop_assume!(first != SCRIPTS);
            let path = joined(root().join(first), &rest);
            prop_assert!(!starts_pass(&root(), &path));
        }

        #[test]
        fn a_path_outside_the_directory_starts_no_pass(outside in parts(), rest in parts()) {
            let base = joined(PathBuf::from("/home/ana"), &outside);
            prop_assume!(!base.starts_with(root()));
            let path = joined(base.join(SCRIPTS), &rest);
            prop_assert!(!starts_pass(&root(), &path));
        }
    }
}
