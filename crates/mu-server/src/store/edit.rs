//! The edit of one configuration file as a part of a change of several files: the write and its
//! undo. Each of the two keeps what somebody else wrote before its check of the file. A write of
//! another process between that check and the write is lost, as [`write::replace_whole`] says.

use std::path::Path;

use crate::write::{self, Replaced};

/// A configuration file whose text changes. One change of several files holds at most one edit of
/// each path, because a second edit does not find the text that it was planned on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct FileEdit {
    /// The path, relative to the configuration directory.
    pub path: String,
    /// The text that the file held when the change was planned.
    pub old: String,
    /// The text that the file gets.
    pub new: String,
}

impl FileEdit {
    /// Writes the new text over the old one, under `root`. It says whether it wrote the file. A
    /// file that holds the new text already stays, as after the edit of another name of the
    /// same file.
    ///
    /// # Errors
    ///
    /// The reason, with the path, if the file holds neither text or is gone, and for a read or a
    /// write that failed.
    pub fn write(&self, root: &Path) -> Result<bool, String> {
        let target = root.join(&self.path);
        match write::replace_whole(&target, &self.path, self.old.as_bytes(), &self.new)? {
            Replaced::Written => Ok(true),
            Replaced::Same => Ok(false),
            Replaced::Other => Err(format!("{}: the file changed during the rename", self.path)),
        }
    }

    /// Writes the old text over the new one, under `root`. A file that holds the old text already
    /// stays.
    ///
    /// # Errors
    ///
    /// The reason, with the path, if the file holds neither text or is gone, and for a read or a
    /// write that failed. The file then stays as it is.
    pub fn undo(&self, root: &Path) -> Result<(), String> {
        let target = root.join(&self.path);
        match write::replace_whole(&target, &self.path, self.new.as_bytes(), &self.old)? {
            Replaced::Written | Replaced::Same => Ok(()),
            Replaced::Other => Err(format!(
                "{}: the file changed after the rename wrote it, so it stays as it is",
                self.path
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::FileEdit;

    const PATH: &str = "clients/global.toml";

    /// The edit of the file from `old` to `new`, and a directory where the file holds `held`, or
    /// where no file is there.
    fn edit_on(held: Option<&str>) -> (FileEdit, tempfile::TempDir) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("clients")).unwrap();
        if let Some(held) = held {
            fs::write(root.path().join(PATH), held).unwrap();
        }
        let edit = FileEdit {
            path: PATH.to_owned(),
            old: "old".to_owned(),
            new: "new".to_owned(),
        };
        (edit, root)
    }

    #[test]
    fn an_edit_of_a_changed_file_writes_nothing() {
        let (edit, root) = edit_on(Some("of a person"));
        let error = edit.write(root.path()).unwrap_err();
        assert!(error.starts_with(PATH), "{error}");
        assert_eq!(
            fs::read_to_string(root.path().join(PATH)).unwrap(),
            "of a person"
        );
    }

    #[test]
    fn an_edit_of_a_missing_file_makes_no_file() {
        let (edit, root) = edit_on(None);
        let error = edit.write(root.path()).unwrap_err();
        assert!(error.starts_with(PATH), "{error}");
        assert!(!root.path().join(PATH).exists());
    }

    #[test]
    fn an_edit_that_is_there_already_writes_nothing() {
        let (edit, root) = edit_on(Some("new"));
        assert_eq!(edit.write(root.path()), Ok(false));
    }

    #[test]
    fn the_undo_of_an_edit_gives_the_old_text() {
        let (edit, root) = edit_on(Some("old"));
        assert_eq!(edit.write(root.path()), Ok(true));
        edit.undo(root.path()).unwrap();
        assert_eq!(fs::read_to_string(root.path().join(PATH)).unwrap(), "old");
    }

    #[test]
    fn the_undo_of_an_edit_makes_no_missing_file() {
        let (edit, root) = edit_on(None);
        let error = edit.undo(root.path()).unwrap_err();
        assert!(error.starts_with(PATH), "{error}");
        assert!(!root.path().join(PATH).exists());
    }
}
