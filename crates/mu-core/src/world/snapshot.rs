//! A snapshot of a configuration directory: each relative path with its bytes, or with the
//! error that the walk met there.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use walkdir::WalkDir;

use super::error::ConfigError;

/// The directory of the client layers, at the top of the configuration directory.
pub const CLIENTS_DIR: &str = "clients";

/// The directory of the Lua scripts of the layers, at the top of the configuration directory.
pub const SCRIPTS_DIR: &str = "scripts";

/// Whether `name` is the name of a Lua file: it ends in `.lua` in any case, and does not start
/// with `.`.
#[must_use]
pub fn is_lua_name(name: &str) -> bool {
    !name.starts_with('.') && name.to_ascii_lowercase().ends_with(".lua")
}

/// What a snapshot holds at one path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapEntry {
    /// A regular file, with its bytes.
    File(Vec<u8>),
    /// An entry that is not a regular file and not a directory, such as a FIFO. It is not read.
    NotRegular,
    /// An entry that the walk could not read, stat or list, or a link that it does not enter
    /// because of a loop or of [`LINKED_DIRS_MAX`].
    Error {
        /// The kind of the error, as text, such as `permission denied`.
        kind: String,
        /// The whole error, as text.
        text: String,
    },
}

impl SnapEntry {
    /// The text of a regular file, or the reason that the entry has none.
    ///
    /// # Errors
    ///
    /// The reason: the entry is no regular file, could not be read, or holds no UTF-8 text.
    pub fn text(&self) -> Result<&str, String> {
        match self {
            Self::File(bytes) => std::str::from_utf8(bytes)
                .map_err(|_| "stream did not contain valid UTF-8".to_owned()),
            Self::NotRegular => Err("not a regular file".to_owned()),
            Self::Error { text, .. } => Err(text.clone()),
        }
    }

    fn of_io(error: &io::Error) -> Self {
        Self::Error {
            kind: error.kind().to_string(),
            text: error.to_string(),
        }
    }
}

/// The files of a configuration directory, read once.
///
/// The snapshot keeps every entry under [`CLIENTS_DIR`] that is not a directory, and each Lua
/// file under [`SCRIPTS_DIR`] and no other file of that directory. Outside these two
/// directories it keeps each file whose name ends in `.toml` in any case. It also keeps each
/// entry that the walk could not read. A path has `/` between
/// its parts, and the directory of the client layers is always `clients`, in any case on disk.
/// The walk follows a link itself, and a link to a directory on the path from the root to the
/// link is an error of the link. It reads only regular files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirSnapshot {
    entries: BTreeMap<String, SnapEntry>,
    top_files: BTreeSet<String>,
}

/// The device and the inode of a directory.
type DirId = (u64, u64);

impl DirSnapshot {
    /// Reads the directory `root`. A missing directory gives an empty snapshot.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] that names `root`, when it exists and is no directory or cannot be read.
    pub fn take(root: &Path) -> Result<Self, ConfigError> {
        let mut snapshot = Self::default();
        let metadata = match fs::metadata(root) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(snapshot),
            Err(error) => return Err(ConfigError::new(root.display(), error.to_string())),
        };
        if !metadata.is_dir() {
            let error = io::Error::from(io::ErrorKind::NotADirectory);
            return Err(ConfigError::new(root.display(), error.to_string()));
        }
        let mut walker = Walker {
            root,
            snapshot: &mut snapshot,
            linked_dirs: 0,
        };
        walker.walk(root, &[], &[(metadata.dev(), metadata.ino())])?;
        Ok(snapshot)
    }

    /// Each path with its entry, in the order of the paths.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &SnapEntry)> {
        self.entries
            .iter()
            .map(|(path, entry)| (path.as_str(), entry))
    }

    /// The entry at `path`.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&SnapEntry> {
        self.entries.get(path)
    }

    /// A copy with the file `path` that holds `bytes`, in place of any entry at that path.
    #[must_use]
    pub fn with_file(&self, path: &str, bytes: Vec<u8>) -> Self {
        let mut copy = self.clone();
        copy.entries.insert(path.to_owned(), SnapEntry::File(bytes));
        copy
    }

    /// A copy with no entry at `path`.
    #[must_use]
    pub fn without(&self, path: &str) -> Self {
        let mut copy = self.clone();
        copy.entries.remove(path);
        copy
    }

    /// A copy where each entry under the directory `from` is also under the directory `to`,
    /// at the same path below it. With `moved`, the copy has no entry under `from`.
    #[must_use]
    pub fn with_dir(&self, from: &str, to: &str, moved: bool) -> Self {
        let mut copy = self.clone();
        let below = |path: &str| {
            path.strip_prefix(from)
                .filter(|rest| rest.starts_with('/'))
                .map(str::to_owned)
        };
        for (path, entry) in &self.entries {
            if let Some(rest) = below(path) {
                if moved {
                    copy.entries.remove(path);
                }
                copy.entries.insert(format!("{to}{rest}"), entry.clone());
            }
        }
        copy
    }

    /// Each entry of the directory of the client layers, the directory itself included.
    pub fn clients(&self) -> impl Iterator<Item = (&str, &SnapEntry)> {
        self.entries().filter(|(path, _)| is_under_clients(path))
    }

    /// Each entry that is outside the directory of the client layers and is no top file.
    pub fn world_entries(&self) -> impl Iterator<Item = (&str, &SnapEntry)> {
        self.entries()
            .filter(|(path, _)| !is_under_clients(path) && !self.top_files.contains(*path))
    }

    /// The entry of [`SERVER_FILE`](super::SERVER_FILE), if the directory holds one. On a file
    /// system that ignores case, the snapshot keeps that file under this name in any case.
    #[must_use]
    pub fn server_file(&self) -> Option<&SnapEntry> {
        self.entries.get(super::SERVER_FILE)
    }
}

/// Whether `name` is the name of a copy that a migration of the configuration keeps beside a
/// file: `<name>.before-<step>`, with a step name of lower case letters, digits and `-`.
fn is_copy_name(name: &str) -> bool {
    name.rsplit_once(".before-").is_some_and(|(stem, step)| {
        !stem.is_empty()
            && !step.is_empty()
            && step
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    })
}

/// Whether `path` is the directory of the client layers or under it.
#[must_use]
pub fn is_under_clients(path: &str) -> bool {
    path == CLIENTS_DIR
        || path
            .strip_prefix(CLIENTS_DIR)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The most directories that the walk enters through a link, in one snapshot.
pub const LINKED_DIRS_MAX: usize = 64;

struct Walker<'a> {
    root: &'a Path,
    snapshot: &'a mut DirSnapshot,
    linked_dirs: usize,
}

impl Walker<'_> {
    /// Walks `directory`, whose parts relative to the root are `prefix`. `above` holds the
    /// directories from the root to `directory`, `directory` included.
    fn walk(
        &mut self,
        directory: &Path,
        prefix: &[String],
        above: &[DirId],
    ) -> Result<(), ConfigError> {
        let walk = WalkDir::new(directory)
            .follow_links(false)
            .min_depth(1)
            .sort_by_file_name();
        for item in walk {
            let entry = match item {
                Ok(entry) => entry,
                Err(error) => {
                    let path = error.path().unwrap_or(directory);
                    let parts = self.parts(directory, prefix, path);
                    let io = error
                        .into_io_error()
                        .unwrap_or_else(|| io::Error::other("the walk failed"));
                    if parts.is_empty() {
                        return Err(ConfigError::new(directory.display(), io.to_string()));
                    }
                    self.keep(&parts, SnapEntry::of_io(&io));
                    continue;
                }
            };
            let parts = self.parts(directory, prefix, entry.path());
            let file_type = entry.file_type();
            if file_type.is_symlink() {
                self.link(entry.path(), directory, &parts, above)?;
            } else if file_type.is_file() {
                self.file(entry.path(), &parts);
            } else if !file_type.is_dir() {
                self.other(&parts);
            }
        }
        Ok(())
    }

    /// Follows the link at `path`.
    fn link(
        &mut self,
        path: &Path,
        directory: &Path,
        parts: &[String],
        above: &[DirId],
    ) -> Result<(), ConfigError> {
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) => {
                if !Self::other_of_scripts(parts) {
                    self.keep(parts, SnapEntry::of_io(&error));
                }
                return Ok(());
            }
        };
        if metadata.is_file() {
            self.file(path, parts);
        } else if metadata.is_dir() {
            let mut chain = above.to_vec();
            for ancestor in path.ancestors().skip(1) {
                if ancestor == directory || !ancestor.starts_with(directory) {
                    break;
                }
                if let Ok(metadata) = fs::metadata(ancestor) {
                    chain.push((metadata.dev(), metadata.ino()));
                }
            }
            let target = (metadata.dev(), metadata.ino());
            if chain.contains(&target) {
                self.keep(
                    parts,
                    SnapEntry::Error {
                        kind: "loop".to_owned(),
                        text: "the link points to a directory that holds it".to_owned(),
                    },
                );
                return Ok(());
            }
            if self.linked_dirs == LINKED_DIRS_MAX {
                self.keep(
                    parts,
                    SnapEntry::Error {
                        kind: "limit".to_owned(),
                        text: format!(
                            "the walk entered {LINKED_DIRS_MAX} directories through links, \
                             so it does not enter this one"
                        ),
                    },
                );
                return Ok(());
            }
            self.linked_dirs += 1;
            chain.push(target);
            self.walk(path, parts, &chain)?;
        } else {
            self.other(parts);
        }
        Ok(())
    }

    /// Reads the regular file at `path`, if the snapshot keeps it.
    fn file(&mut self, path: &Path, parts: &[String]) {
        if !Self::kept(parts) {
            return;
        }
        let entry = match fs::read(path) {
            Ok(bytes) => SnapEntry::File(bytes),
            Err(error) => SnapEntry::of_io(&error),
        };
        self.keep(parts, entry);
    }

    /// Keeps an entry that is neither a file nor a directory, if the snapshot keeps its path.
    fn other(&mut self, parts: &[String]) {
        if Self::kept(parts) {
            self.keep(parts, SnapEntry::NotRegular);
        }
    }

    /// Whether the snapshot keeps a file at `parts`: every file under the directory of the
    /// client layers, a Lua file under the directory of the scripts, and a file outside both
    /// whose name ends in `.toml` in any case. A copy that a migration left is no file of the
    /// configuration, so the snapshot keeps none.
    fn kept(parts: &[String]) -> bool {
        if parts.last().is_some_and(|name| is_copy_name(name)) {
            return false;
        }
        match parts {
            [first, ..] if first == CLIENTS_DIR => true,
            [first, .., name] if first == SCRIPTS_DIR => is_lua_name(name),
            [.., name] => name.to_ascii_lowercase().ends_with(".toml"),
            [] => false,
        }
    }

    /// Whether `parts` is a path under the directory of the scripts whose name is not that of
    /// a Lua file. The snapshot ignores a link there that it cannot follow.
    fn other_of_scripts(parts: &[String]) -> bool {
        matches!(parts, [first, .., name] if first == SCRIPTS_DIR && !is_lua_name(name))
    }

    /// Keeps `entry` at `parts`. A top-level entry that is
    /// [`SERVER_FILE`](super::SERVER_FILE) in any case is kept under that name as a top file,
    /// whatever kind of entry it is.
    fn keep(&mut self, parts: &[String], mut entry: SnapEntry) {
        let mut path = parts.join("/");
        if let [name] = parts {
            match canonical_top(self.root, name) {
                Ok(Some(top)) if top == super::SERVER_FILE => {
                    top.clone_into(&mut path);
                    self.snapshot.top_files.insert(path.clone());
                }
                Ok(_) => {}
                Err(error) => entry = SnapEntry::of_io(&error),
            }
        }
        self.snapshot.entries.insert(path, entry);
    }

    /// The parts of `path`, which is under `directory`, relative to the root. A top-level
    /// directory that is the directory of the client layers in another case is named
    /// [`CLIENTS_DIR`].
    /// The error of the check of a top-level name is kept as an entry at that name.
    fn parts(&mut self, directory: &Path, prefix: &[String], path: &Path) -> Vec<String> {
        let mut parts = prefix.to_vec();
        if let Ok(rest) = path.strip_prefix(directory) {
            parts.extend(
                rest.components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned()),
            );
        }
        if let Some(first) = parts.first_mut() {
            match canonical_top(self.root, first) {
                Ok(Some(CLIENTS_DIR)) => CLIENTS_DIR.clone_into(first),
                Ok(_) => {}
                Err(error) => {
                    let name = first.clone();
                    self.snapshot
                        .entries
                        .entry(name)
                        .or_insert_with(|| SnapEntry::of_io(&error));
                }
            }
        }
        parts
    }
}

/// The name that the top-level entry `name` stands for: [`CLIENTS_DIR`] or
/// [`SERVER_FILE`](super::SERVER_FILE) when `name` is that name in any case and the same entry,
/// else none. On a file system that ignores case, `Server.toml` is `server.toml`.
fn canonical_top(root: &Path, name: &str) -> io::Result<Option<&'static str>> {
    for top in [CLIENTS_DIR, super::SERVER_FILE] {
        if !name.eq_ignore_ascii_case(top) {
            continue;
        }
        if name == top {
            return Ok(Some(top));
        }
        return match same_entry(&root.join(name), &root.join(top)) {
            Ok(true) => Ok(Some(top)),
            Ok(false) => Ok(None),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        };
    }
    Ok(None)
}

/// Whether `a` and `b` are one entry: the same device and inode. It reads the metadata of each,
/// not of the target of a link, and opens neither, so a FIFO or a broken link cannot stop it.
fn same_entry(a: &Path, b: &Path) -> io::Result<bool> {
    let (a, b) = (fs::symlink_metadata(a)?, fs::symlink_metadata(b)?);
    Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paths that a snapshot keeps of a directory with `files` under `scripts/global`.
    fn kept_of(files: &[&str]) -> Vec<String> {
        let dir = tempfile::tempdir().expect("a directory");
        let scripts = dir.path().join("scripts/global");
        fs::create_dir_all(&scripts).expect("the directories");
        for file in files {
            fs::write(scripts.join(file), "").expect("the file");
        }
        let snapshot = DirSnapshot::take(dir.path()).expect("the snapshot");
        snapshot
            .entries()
            .map(|(path, _)| path.to_owned())
            .collect()
    }

    /// A snapshot of a directory with one empty file at each of `files`.
    fn of(files: &[&str]) -> DirSnapshot {
        let dir = tempfile::tempdir().expect("a directory");
        for file in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().expect("a parent")).expect("the directories");
            fs::write(path, "").expect("the file");
        }
        DirSnapshot::take(dir.path()).expect("the snapshot")
    }

    fn paths(snapshot: &DirSnapshot) -> Vec<&str> {
        snapshot.entries().map(|(path, _)| path).collect()
    }

    #[test]
    fn a_copy_is_no_file_of_the_configuration() {
        let snapshot = of(&[
            "clients/global.toml",
            "clients/global.toml.before-echo-mode",
            "characters/alpha/aria.toml.before-port-name",
            "scripts/global/a.lua.before-x",
            "clients/global.toml.before-Echo",
        ]);
        assert_eq!(
            paths(&snapshot),
            ["clients/global.toml", "clients/global.toml.before-Echo"]
        );
    }

    #[test]
    fn without_drops_one_entry() {
        let snapshot = of(&["characters/alpha/aria.toml", "characters/alpha/ann.toml"]);
        assert_eq!(
            paths(&snapshot.without("characters/alpha/aria.toml")),
            ["characters/alpha/ann.toml"]
        );
    }

    #[test]
    fn with_dir_copies_the_entries_of_a_directory() {
        let snapshot = of(&["scripts/games/alpha/g.lua", "scripts/games/alphabet/h.lua"]);
        assert_eq!(
            paths(&snapshot.with_dir("scripts/games/alpha", "scripts/games/beta", false)),
            [
                "scripts/games/alpha/g.lua",
                "scripts/games/alphabet/h.lua",
                "scripts/games/beta/g.lua"
            ]
        );
    }

    #[test]
    fn with_dir_moves_the_entries_of_a_directory() {
        let snapshot = of(&["scripts/games/alpha/g.lua", "scripts/games/alphabet/h.lua"]);
        assert_eq!(
            paths(&snapshot.with_dir("scripts/games/alpha", "scripts/games/beta", true)),
            ["scripts/games/alphabet/h.lua", "scripts/games/beta/g.lua"]
        );
    }

    #[test]
    fn the_snapshot_keeps_lua_files() {
        // Each name has its own directory: some file systems hold them as one name.
        assert_eq!(kept_of(&["a.lua"]), ["scripts/global/a.lua"]);
        assert_eq!(kept_of(&["A.LUA"]), ["scripts/global/A.LUA"]);
    }

    #[test]
    fn the_snapshot_drops_other_files_of_scripts() {
        let files = ["a.lua~", "notes.txt", "notes.toml", ".#a.lua", ".a.lua.swp"];
        assert_eq!(kept_of(&files), Vec::<String>::new());
    }

    #[test]
    fn a_link_to_nothing_under_scripts_counts_by_its_name() {
        let dir = tempfile::tempdir().expect("a directory");
        let scripts = dir.path().join("scripts/global");
        fs::create_dir_all(&scripts).expect("the directories");
        for name in [".#a.lua", "b.lua"] {
            std::os::unix::fs::symlink("nothing", scripts.join(name)).expect("the link");
        }
        let snapshot = DirSnapshot::take(dir.path()).expect("the snapshot");
        let kept: Vec<_> = snapshot
            .entries()
            .map(|(path, entry)| (path, matches!(entry, SnapEntry::Error { .. })))
            .collect();
        assert_eq!(kept, [("scripts/global/b.lua", true)]);
    }
}
