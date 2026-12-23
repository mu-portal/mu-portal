//! The journal of `mu server`: a file by default, or memory on request. Also the path of the
//! file that keeps the pictures.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::{Args, ValueEnum};
use mu_core::{FileJournal, Journal};
use mu_identity::private_file::{PrivatePathError, checked_dir, current_uid, private_dir};

use crate::env_path::{PathValue, parse_path, xdg_base};

/// The variable that chooses the kind of journal.
pub const JOURNAL_KIND_ENV: &str = "MU_JOURNAL_KIND";

/// The variable that names the journal file of the kind `db`.
pub const JOURNAL_FILE_ENV: &str = "MU_JOURNAL_FILE";

/// Where the server keeps its journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum JournalKind {
    /// A SQLite file that keeps every event across a restart.
    #[default]
    Db,
    /// Memory, with no file. A restart loses the events.
    Memory,
}

/// The flags `--journal-kind` and `--journal-file`, with their variables.
#[derive(Clone, Debug, Default, Args)]
pub struct JournalArgs {
    /// Where the server keeps its journal: `db` keeps a SQLite file, and `memory` keeps no file.
    #[arg(long, env = JOURNAL_KIND_ENV, value_enum, default_value_t)]
    journal_kind: JournalKind,

    /// The journal file of the kind `db`. The default is `$XDG_DATA_HOME/mu/journal.db`, else
    /// `~/.local/share/mu/journal.db`. The server creates the file, and its directory with the
    /// mode 0700, if they do not exist.
    #[arg(long, env = JOURNAL_FILE_ENV, value_name = "PATH", value_parser = parse_path)]
    journal_file: Option<PathValue>,
}

/// The journal that the flags and the variables choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// A journal in memory.
    Memory,
    /// A journal file, at a path that can be relative.
    File(PathBuf),
    /// The default journal file.
    Default,
}

/// The usage error of a journal file with a memory journal.
pub const FILE_WITH_MEMORY: &str = "a journal file needs the journal kind db: \
    give no --journal-file or MU_JOURNAL_FILE with --journal-kind memory";

impl JournalArgs {
    /// The path of `--journal-file` or of its variable, with no check of the kind. An empty
    /// path counts as none.
    #[must_use]
    pub fn file(&self) -> Option<&std::path::Path> {
        self.journal_file.as_ref().and_then(PathValue::path)
    }

    /// The choice of the flags and their variables. An empty path counts as none.
    ///
    /// # Errors
    ///
    /// [`FILE_WITH_MEMORY`] for a journal file with the kind `memory`.
    pub fn choice(&self) -> Result<Choice, &'static str> {
        let file = self.journal_file.as_ref().and_then(PathValue::path);
        match (self.journal_kind, file) {
            (JournalKind::Memory, Some(_)) => Err(FILE_WITH_MEMORY),
            (JournalKind::Memory, None) => Ok(Choice::Memory),
            (JournalKind::Db, Some(path)) => Ok(Choice::File(path.to_path_buf())),
            (JournalKind::Db, None) => Ok(Choice::Default),
        }
    }
}

/// The data directory: `mu` under the value `data_home` of `XDG_DATA_HOME`, else
/// `.local/share/mu` under the value `home` of `HOME`. An empty or relative value counts as unset.
#[must_use]
pub fn data_dir(data_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    xdg_base(data_home)
        .map(|base| base.join("mu"))
        .or_else(|| xdg_base(home).map(|home| home.join(".local").join("share").join("mu")))
}

/// The file `journal.db` in the [`data_dir`] of the same values.
#[must_use]
pub fn default_journal(data_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    data_dir(data_home, home).map(|dir| dir.join("journal.db"))
}

/// The file of the pictures: `mu/images.db` under the value `cache_home` of `XDG_CACHE_HOME`,
/// else `.cache/mu/images.db` under the value `home` of `HOME`. An empty or relative value counts
/// as unset.
#[must_use]
pub fn default_pictures(cache_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    xdg_base(cache_home)
        .or_else(|| xdg_base(home).map(|home| home.join(".cache")))
        .map(|base| base.join("mu").join("images.db"))
}

/// The absolute path of the journal file of `choice`, or none for a journal in memory.
///
/// # Errors
///
/// A text for a default file with no data directory and no home directory, or for a relative
/// path when the current directory cannot be read.
pub fn journal_path(choice: &Choice) -> Result<Option<PathBuf>, String> {
    let path = match choice {
        Choice::Memory => return Ok(None),
        Choice::File(path) => path.clone(),
        Choice::Default => default_journal(
            std::env::var_os("XDG_DATA_HOME"),
            std::env::var_os("HOME"),
        )
        .ok_or_else(|| {
            "the journal file has no directory: set XDG_DATA_HOME or HOME, or give --journal-file"
                .to_owned()
        })?,
    };
    std::path::absolute(&path)
        .map(Some)
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// The directory of an absolute journal path.
fn journal_dir(path: &Path) -> &Path {
    path.parent().unwrap_or_else(|| Path::new("/"))
}

/// Refuses a directory above `dir` that another user can change: one that another user than
/// `owner` or root owns, or one that the group or others can write with no sticky bit. Such a
/// user could put another directory in the place of `dir` after its check. A directory that
/// does not exist yet is skipped.
///
/// # Errors
///
/// A text that names the directory.
pub fn safe_parents(dir: &Path, owner: u32) -> Result<(), String> {
    for parent in dir.ancestors().skip(1) {
        let metadata = match fs::metadata(parent) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{}: {error}", parent.display())),
        };
        if metadata.uid() != owner && metadata.uid() != 0 {
            return Err(format!(
                "{}: the directory of the user {} holds the journal, so that user can change it",
                parent.display(),
                metadata.uid()
            ));
        }
        let mode = metadata.mode();
        if mode & 0o022 != 0 && mode & 0o1000 == 0 {
            return Err(format!(
                "{}: the group or others can write the directory, which holds the journal (mode {:o})",
                parent.display(),
                mode & 0o7777
            ));
        }
    }
    Ok(())
}

/// The check of a restart for the journal file at `path`: its directories, and the header of
/// the file. It creates nothing and takes no lock, because the running server can hold the
/// lock of the file. A directory or a file that does not exist yet passes, because the new run
/// creates it.
///
/// # Errors
///
/// A text that names the directory or the file.
pub fn check_journal(path: &Path) -> Result<(), String> {
    let dir = journal_dir(path);
    safe_parents(dir, current_uid())?;
    match checked_dir(dir, current_uid()) {
        Err(PrivatePathError::Io { source, .. }) if source.kind() == io::ErrorKind::NotFound => {
            return Ok(());
        }
        checked => checked.map_err(|error| error.to_string())?,
    }
    FileJournal::check_header(path).map_err(|error| error.to_string())
}

/// Makes the private directory of the journal file at `path` and opens the file.
///
/// # Errors
///
/// A text that names the directory or the file, and the cause.
pub fn open_journal(path: &Path) -> Result<Arc<dyn Journal>, String> {
    let dir = journal_dir(path);
    safe_parents(dir, current_uid())?;
    private_dir(dir, current_uid()).map_err(|error| error.to_string())?;
    let journal = FileJournal::open(path).map_err(|error| error.to_string())?;
    Ok(Arc::new(journal))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use clap::Parser as _;

    use super::*;

    #[derive(clap::Parser)]
    struct Cli {
        #[command(flatten)]
        journal: JournalArgs,
    }

    fn args(flags: &[&str]) -> JournalArgs {
        Cli::try_parse_from(std::iter::once("mu").chain(flags.iter().copied()))
            .unwrap()
            .journal
    }

    #[test]
    fn the_choice_of_the_flags() {
        let cases: [(&[&str], Result<Choice, &str>); 5] = [
            (&["--journal-kind", "db"], Ok(Choice::Default)),
            (&["--journal-file", "f.db"], Ok(Choice::File("f.db".into()))),
            (&["--journal-kind", "memory"], Ok(Choice::Memory)),
            (
                &["--journal-kind", "memory", "--journal-file", "f.db"],
                Err(FILE_WITH_MEMORY),
            ),
            (
                &["--journal-kind", "memory", "--journal-file", ""],
                Ok(Choice::Memory),
            ),
        ];
        for (flags, expected) in cases {
            assert_eq!(args(flags).choice(), expected, "{flags:?}");
        }
    }

    #[test]
    fn the_default_file() {
        assert_eq!(
            default_journal(Some("/data".into()), Some("/home/a".into())),
            Some(PathBuf::from("/data/mu/journal.db"))
        );
        for data in [None, Some("".into()), Some("data".into())] {
            assert_eq!(
                default_journal(data, Some("/home/a".into())),
                Some(PathBuf::from("/home/a/.local/share/mu/journal.db"))
            );
        }
        assert_eq!(default_journal(None, None), None);
    }

    #[test]
    fn the_cache_file_follows_xdg() {
        assert_eq!(
            default_pictures(Some("/cache".into()), Some("/home/a".into())),
            Some(PathBuf::from("/cache/mu/images.db"))
        );
        for cache in [None, Some("".into()), Some("cache".into())] {
            assert_eq!(
                default_pictures(cache, Some("/home/a".into())),
                Some(PathBuf::from("/home/a/.cache/mu/images.db"))
            );
        }
        assert_eq!(default_pictures(None, None), None);
    }

    #[test]
    fn a_parent_that_others_can_write_is_refused() {
        let uid = current_uid();
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("shared");
        fs::create_dir(&shared).unwrap();
        let journal = shared.join("mu");
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
        let error = safe_parents(&journal, uid).unwrap_err();
        assert!(error.contains(&shared.display().to_string()), "{error}");
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o1777)).unwrap();
        assert_eq!(safe_parents(&journal, uid), Ok(()));
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(safe_parents(&journal.join("not").join("yet"), uid), Ok(()));
    }

    #[test]
    fn the_check_of_a_restart_passes_a_missing_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            check_journal(&dir.path().join("mu").join("journal.db")),
            Ok(())
        );
    }

    #[test]
    fn the_check_of_a_restart_reads_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let mu = dir.path().join("mu");
        fs::create_dir(&mu).unwrap();
        fs::set_permissions(&mu, fs::Permissions::from_mode(0o700)).unwrap();
        let path = mu.join("journal.db");
        fs::write(&path, b"not a journal").unwrap();
        let error = check_journal(&path).unwrap_err();
        assert!(error.contains("is not a mu journal"), "{error}");
    }

    #[test]
    fn a_parent_of_another_user_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let error = safe_parents(&dir.path().join("mu"), current_uid() + 1).unwrap_err();
        assert!(error.contains("the user"), "{error}");
    }
}
