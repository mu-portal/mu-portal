//! The age encryption of a journal backup: the keys of a new backup, and the read of an encrypted
//! one.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Cursor, Read};
use std::path::{Path, PathBuf};

use age::armor::ArmoredReader;
use age::secrecy::SecretString;
use age::{DecryptError, Decryptor, Encryptor, IdentityFile, pq, scrypt};
use clap::Args;

use crate::password;

/// What the prompts ask for.
const PASSPHRASE: &str = "passphrase";

/// The scrypt work factor of a new backup, which is the default of the `age` tool.
const WORK_FACTOR: u8 = 18;

/// The highest scrypt work factor that a restore accepts, which is the default of the `age` tool.
const MAX_WORK_FACTOR: u8 = 22;

/// The start of an age file in the binary form, with no version number.
const BINARY_MARK: &[u8] = b"age-encryption.org/";

/// The start of an age file in the text form.
const TEXT_MARK: &[u8] = b"-----BEGIN AGE ENCRYPTED FILE-----";

/// What a secret key of age starts with.
const SECRET_KEY_START: &str = "AGE-SECRET-KEY-";

const DAMAGED: &str = "the backup is damaged or ends early";

/// The options of `mu journal backup` that encrypt the backup.
#[derive(Clone, Debug, Args)]
pub struct EncryptArgs {
    /// Encrypt the backup to this post-quantum age public key, `age1pq1...`. Can repeat
    #[arg(long, value_name = "KEY")]
    recipient: Vec<String>,
    /// Encrypt the backup to each public key of this file, one on each line. Can repeat
    #[arg(long, value_name = "FILE")]
    recipients_file: Vec<PathBuf>,
    /// Encrypt the backup with a passphrase, which the verb asks for or reads from stdin. The
    /// option takes no value
    #[arg(long, conflicts_with_all = ["recipient", "recipients_file"])]
    passphrase: bool,
}

impl EncryptArgs {
    /// The encryption that the options ask for, or `None` for a plain backup. `file` names the
    /// backup in the prompt for a passphrase.
    ///
    /// # Errors
    ///
    /// A key that is no post-quantum public key, a recipients file that does not read or holds no
    /// key, or no passphrase. The text never shows a secret key.
    pub fn encryptor(&self, file: &Path) -> Result<Option<Encryptor>, String> {
        if self.passphrase {
            let passphrase = password::ask(PASSPHRASE, &file.display().to_string())
                .map_err(|error| error.to_string())?;
            let mut recipient = scrypt::Recipient::new(SecretString::from(passphrase));
            recipient.set_work_factor(WORK_FACTOR);
            return encrypt_to(&[recipient]).map(Some);
        }
        let mut recipients = Vec::new();
        for key in &self.recipient {
            recipients.push(public_key(key).map_err(|error| format!("--recipient: {error}"))?);
        }
        for path in &self.recipients_file {
            recipients.extend(recipients_of(path)?);
        }
        if recipients.is_empty() {
            return Ok(None);
        }
        encrypt_to(&recipients).map(Some)
    }
}

fn encrypt_to<R: age::Recipient>(recipients: &[R]) -> Result<Encryptor, String> {
    Encryptor::with_recipients(recipients.iter().map(|recipient| recipient as _))
        .map_err(|error| error.to_string())
}

/// The public key `text`. The error does not hold `text`, which can be a secret key.
fn public_key(text: &str) -> Result<pq::Recipient, &'static str> {
    text.parse().map_err(|_| {
        if text.starts_with("age1pq1") {
            "the public key is incomplete or has a wrong character"
        } else {
            "not a post-quantum age public key, which starts with age1pq1"
        }
    })
}

/// The keys of the recipients file `path`.
fn recipients_of(path: &Path) -> Result<Vec<pq::Recipient>, String> {
    let (shown, file) = key_file("--recipients-file", path)?;
    let text = io::read_to_string(file).map_err(|error| format!("{shown}: {error}"))?;
    let recipients = (1_u64..)
        .zip(text.lines())
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            public_key(line).map_err(|error| format!("{shown}: line {number}: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if recipients.is_empty() {
        return Err(format!("{shown}: the file holds no public key"));
    }
    Ok(recipients)
}

/// If `text` holds a secret key of age at any place: the start of a key, `PQ-` for a post-quantum
/// key, the digit 1, and the data. The start alone is no key, because the name of a file can hold
/// it.
fn holds_secret_key(text: &[u8]) -> bool {
    /// Shorter than the data of each kind of key.
    const DATA: usize = 32;
    let start = SECRET_KEY_START.as_bytes();
    let text = text.to_ascii_uppercase();
    (0..text.len())
        .filter_map(|at| text[at..].strip_prefix(start))
        .map(|rest| rest.strip_prefix(b"PQ-").unwrap_or(rest))
        .filter_map(|rest| rest.strip_prefix(b"1"))
        .any(|data| {
            let length = data.iter().take_while(|byte| byte.is_ascii_alphanumeric());
            length.count() >= DATA
        })
}

/// Opens the key file `path` of `option`. The name for the errors comes with it: the path, or
/// only `option` if the path holds a secret key, which a user can give in the place of a file.
fn key_file(option: &str, path: &Path) -> Result<(String, File), String> {
    let secret = holds_secret_key(path.as_os_str().as_encoded_bytes());
    let shown = if secret {
        option.to_owned()
    } else {
        path.display().to_string()
    };
    match File::open(path) {
        Ok(file) => Ok((shown, file)),
        Err(_) if secret => Err(format!(
            "{option}: the value holds a secret key, and the option takes a file"
        )),
        Err(error) => Err(format!("{shown}: {error}")),
    }
}

/// The text of a backup, plain or decrypted.
pub type Source = Box<dyn BufRead + Send>;

/// The bytes of an age file, in either form.
type AgeInput = ArmoredReader<BufReader<Box<dyn Read + Send>>>;

/// A secret key of an identity file.
pub type Identity = Box<dyn age::Identity + Send + Sync>;

/// A backup file whose start is read.
pub enum Backup {
    /// Not an age file.
    Plain(Source),
    /// An age file, in the binary form or in the text form.
    Encrypted(Box<Decryptor<AgeInput>>),
}

impl Backup {
    /// Reads the start of `input`, and the header of an age file.
    ///
    /// # Errors
    ///
    /// An input that does not read, or an age file with a bad header.
    pub fn read(mut input: impl Read + Send + 'static) -> Result<Self, String> {
        let longest = BINARY_MARK.len().max(TEXT_MARK.len());
        let mut start = Vec::with_capacity(longest);
        input
            .by_ref()
            .take(longest as u64)
            .read_to_end(&mut start)
            .map_err(|error| error.to_string())?;
        let encrypted = start.starts_with(BINARY_MARK) || start.starts_with(TEXT_MARK);
        let whole = Cursor::new(start).chain(input);
        if !encrypted {
            return Ok(Self::Plain(Box::new(BufReader::new(whole))));
        }
        Decryptor::new_buffered(ArmoredReader::new(Box::new(whole) as _))
            .map(|decryptor| Self::Encrypted(Box::new(decryptor)))
            .map_err(|error| match error {
                DecryptError::UnknownFormat => {
                    "the backup is damaged, or a later version of age made it".to_owned()
                }
                DecryptError::Io(error) if !is_damage(&error) => error.to_string(),
                _ => DAMAGED.to_owned(),
            })
    }

    /// The secret keys of the identity files `paths`, which must fit the kind of the backup
    /// `file`: one or more files for a backup to public keys, and none for each other backup.
    ///
    /// # Errors
    ///
    /// Files that do not fit the kind, or a file that does not read or holds no key. The text
    /// never shows a secret key.
    pub fn identities(&self, file: &Path, paths: &[PathBuf]) -> Result<Vec<Identity>, String> {
        let misfit = match self {
            Self::Plain(_) if !paths.is_empty() => {
                "the backup is not encrypted, or its first bytes are damaged: a plain backup takes no --identity"
            }
            Self::Encrypted(decryptor) if decryptor.is_scrypt() && !paths.is_empty() => {
                "the backup has a passphrase, so it takes no --identity"
            }
            Self::Encrypted(decryptor) if !decryptor.is_scrypt() && paths.is_empty() => {
                "the backup is encrypted to a key: name the file of the secret key with --identity"
            }
            _ => {
                let mut identities = Vec::new();
                for path in paths {
                    identities.extend(identities_of(path)?);
                }
                return Ok(identities);
            }
        };
        Err(format!("{}: {misfit}", file.display()))
    }

    /// The text of the backup `file`, which decrypts as the caller reads it. If the backup has a
    /// passphrase, this asks for it. Otherwise one of `identities` must open an age file.
    ///
    /// # Errors
    ///
    /// No passphrase, a key or a passphrase that does not fit, or a damaged header. Damage after
    /// the header is an error of a later read.
    pub fn open(self, file: &Path, identities: &[Identity]) -> Result<Source, String> {
        let decryptor = match self {
            Self::Plain(source) => return Ok(source),
            Self::Encrypted(decryptor) => decryptor,
        };
        let shown = file.display();
        let (opened, misfit) = if decryptor.is_scrypt() {
            let passphrase = password::ask_once(PASSPHRASE, &shown.to_string())
                .map_err(|error| error.to_string())?;
            let mut identity = scrypt::Identity::new(SecretString::from(passphrase));
            identity.set_max_work_factor(MAX_WORK_FACTOR);
            (
                decryptor.decrypt(std::iter::once(&identity as _)),
                "the passphrase is wrong or the backup is damaged",
            )
        } else {
            (
                decryptor.decrypt(identities.iter().map(|identity| &**identity as _)),
                "no identity opens the backup, or the backup is damaged",
            )
        };
        match opened {
            Ok(text) => Ok(Box::new(BufReader::new(Decrypted(text)))),
            Err(DecryptError::NoMatchingKeys | DecryptError::DecryptionFailed) => {
                Err(format!("{shown}: {misfit}"))
            }
            Err(DecryptError::ExcessiveWork { required, .. }) => Err(format!(
                "{shown}: the passphrase of the backup has the work factor {required}, and mu accepts at most {MAX_WORK_FACTOR}"
            )),
            Err(_) => Err(format!("{shown}: {DAMAGED}")),
        }
    }
}

/// The secret keys of the identity file `path`.
fn identities_of(path: &Path) -> Result<Vec<Identity>, String> {
    let (shown, file) = key_file("--identity", path)?;
    // The error of a bad line never holds its text.
    let identities = IdentityFile::from_buffer(BufReader::new(file))
        .map_err(|error| {
            if error.kind() == io::ErrorKind::InvalidData {
                format!("{shown}: {error}: mu reads keys that start with {SECRET_KEY_START}PQ-1")
            } else {
                format!("{shown}: {error}")
            }
        })?
        .into_identities()
        .map_err(|error| format!("{shown}: {error}"))?;
    if identities.is_empty() {
        return Err(format!("{shown}: the file holds no identity"));
    }
    Ok(identities)
}

/// If `error` comes from the bytes of an age file, and not from the disk.
fn is_damage(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
    )
}

/// The decrypted text of a backup. An age file that is damaged or ends early fails a read with
/// the text of `mu`, and an error of the disk stays as it is.
struct Decrypted<R>(R);

impl<R: Read> Read for Decrypted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(|error| {
            if is_damage(&error) {
                io::Error::new(error.kind(), DAMAGED)
            } else {
                error
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The kind that the read of `bytes` gives, or its error.
    fn kind(bytes: &'static [u8]) -> Result<&'static str, String> {
        Backup::read(bytes).map(|backup| match backup {
            Backup::Plain(_) => "plain",
            Backup::Encrypted(_) => "encrypted",
        })
    }

    #[test]
    fn the_start_of_a_file_gives_its_kind() {
        for plain in [
            b"".as_slice(),
            b"{}\n",
            b"age-encryption",
            b"{\"format\":\"mu-journal-backup\",\"version\":2}\n",
        ] {
            assert_eq!(kind(plain), Ok("plain"), "{plain:?}");
        }
        let later = kind(b"age-encryption.org/v2\nthe rest of a later version\n").unwrap_err();
        assert!(later.contains("a later version of age"), "{later}");
        for cut in [
            b"age-encryption.org/v1\n".as_slice(),
            b"-----BEGIN AGE ENCRYPTED FILE-----\n",
        ] {
            assert_eq!(kind(cut), Err(DAMAGED.to_owned()), "{cut:?}");
        }
    }

    /// A disk that fails each read.
    struct BadDisk;

    impl Read for BadDisk {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("the disk failed"))
        }
    }

    #[test]
    fn an_error_of_the_disk_in_the_header_is_no_damage() {
        let start = b"age-encryption.org/v1\n-> X25519 a part of a header".as_slice();
        let error = Backup::read(start.chain(BadDisk)).err();
        assert_eq!(error.as_deref(), Some("the disk failed"));
    }

    #[test]
    fn a_plain_backup_keeps_its_first_bytes() {
        let text = "{\"format\":\"mu-journal-backup\",\"version\":2}\nnext\n";
        let backup = Backup::read(text.as_bytes()).unwrap();
        let mut read = String::new();
        backup
            .open(Path::new("b.jsonl"), &[])
            .unwrap()
            .read_to_string(&mut read)
            .unwrap();
        assert_eq!(read, text);
    }
}
