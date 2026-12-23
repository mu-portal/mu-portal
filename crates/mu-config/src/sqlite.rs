//! The header of a SQLite file, read with no lock and no write.

use std::fs::File;
use std::io::{self, Read as _};
use std::path::Path;

/// The first bytes of each SQLite file.
const MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The fields of a SQLite header that mu reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// The `user_version`, which holds the format of a file of mu.
    pub user_version: i64,
    /// The `application_id`, which names the kind of file.
    pub application_id: i64,
}

/// The header of the file at `path`, or none for a file that is not SQLite.
///
/// # Errors
///
/// The error of the open or of the read of the file.
pub fn sqlite_header(path: &Path) -> io::Result<Option<Header>> {
    let mut header = Vec::with_capacity(100);
    File::open(path)?.take(100).read_to_end(&mut header)?;
    let field = |at: usize| {
        header
            .get(at..at + 4)
            .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
            .map(|bytes| i64::from(i32::from_be_bytes(bytes)))
    };
    if !header.starts_with(MAGIC) {
        return Ok(None);
    }
    // The header keeps `user_version` at byte 60 and `application_id` at byte 68.
    Ok(field(60)
        .zip(field(68))
        .map(|(user_version, application_id)| Header {
            user_version,
            application_id,
        }))
}
