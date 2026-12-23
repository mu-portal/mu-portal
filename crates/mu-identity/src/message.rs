//! The messages between a server and a device before HTTP/2 starts. A message is a length of
//! four bytes and then JSON.

use std::io;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};

use crate::code::{Commitment, Nonce};
use crate::relays::Reach;
use crate::token::Token;

/// The most bytes of a message, without its length.
pub const MESSAGE_MAX: usize = 16 * 1024;

/// The first message of a server on an API connection. It says that the server accepted the
/// device, and it holds the ways to reach the server from now on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// How the device reaches the server.
    pub reach: Reach,
}

/// A message of a device during a pairing.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FromDevice {
    /// The first message: the token of the link and the name of the device.
    Join {
        /// The token of the link.
        token: Token,
        /// The name that the device asks for.
        name: String,
    },
    /// Another name, after [`FromServer::NameInUse`].
    Name {
        /// The name that the device asks for.
        name: String,
    },
    /// The number of the device for the code, after [`FromServer::Commit`].
    Nonce {
        /// The number.
        nonce: Nonce,
    },
}

/// A message of a server during a pairing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FromServer {
    /// Another device has the name.
    NameInUse,
    /// The server accepted the name. The hash fixes its number for the code.
    Commit {
        /// The hash.
        hash: Commitment,
    },
    /// The server asks its user now, so the device shows the code.
    Asking {
        /// The number of the server for the code.
        nonce: Nonce,
    },
    /// The server stored the device.
    Paired,
    /// The pairing ended with no device.
    Refused(Refusal),
}

/// Why a pairing ended with no device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// The token is not the one of the open pairing.
    Token,
    /// Another device holds the pairing.
    Busy,
    /// The name is no device name.
    Name,
    /// The user of the server said no.
    No,
    /// The user of the server gave no answer in time.
    NoAnswer,
    /// `mu pair` ended before the answer.
    Stopped,
    /// The server could not store the device.
    Store,
}

/// Writes one message.
///
/// # Errors
///
/// The error of the stream, or [`io::ErrorKind::InvalidData`] for a message over
/// [`MESSAGE_MAX`].
pub async fn write<W>(stream: &mut W, message: &(impl Serialize + Sync)) -> io::Result<()>
where
    W: AsyncWrite + Unpin + Send,
{
    let bytes = serde_json::to_vec(message).map_err(|_| unreadable())?;
    let length = u32::try_from(bytes.len())
        .ok()
        .filter(|_| bytes.len() <= MESSAGE_MAX)
        .ok_or_else(too_long)?;
    stream.write_u32(length).await?;
    stream.write_all(&bytes).await?;
    stream.flush().await
}

/// Reads one message, and no byte after it.
///
/// # Errors
///
/// The error of the stream, or [`io::ErrorKind::InvalidData`] for a message over
/// [`MESSAGE_MAX`] or of another form. The error holds nothing of the message.
pub async fn read<T, R>(stream: &mut R) -> io::Result<T>
where
    T: DeserializeOwned,
    R: AsyncRead + Unpin + Send,
{
    let length = usize::try_from(stream.read_u32().await?)
        .ok()
        .filter(|length| *length <= MESSAGE_MAX)
        .ok_or_else(too_long)?;
    let mut bytes = vec![0; length];
    stream.read_exact(&mut bytes).await?;
    serde_json::from_slice(&bytes).map_err(|_| unreadable())
}

fn too_long() -> io::Error {
    let text = format!("a message is longer than {MESSAGE_MAX} bytes");
    io::Error::new(io::ErrorKind::InvalidData, text)
}

fn unreadable() -> io::Error {
    let text = "this build of mu cannot read a message of the other side";
    io::Error::new(io::ErrorKind::InvalidData, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_message_over_the_limit_is_refused() {
        let name = |length| FromDevice::Name {
            name: "a".repeat(length),
        };
        let mut sent = Vec::new();
        let error = write(&mut sent, &name(MESSAGE_MAX)).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(sent, [0; 0]);

        // The length alone is enough: the reader waits for no byte of the message.
        let mut length = u32::try_from(MESSAGE_MAX + 1)
            .unwrap()
            .to_be_bytes()
            .to_vec();
        length.push(b'{');
        let error = read::<FromDevice, _>(&mut &length[..]).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("16384"), "{error}");
    }

    #[tokio::test]
    async fn the_reader_takes_only_the_message() {
        let mut sent = Vec::new();
        write(&mut sent, &FromServer::Paired).await.unwrap();
        sent.extend_from_slice(b"PRI * HTTP/2.0");
        let mut stream = &sent[..];
        let message: FromServer = read(&mut stream).await.unwrap();
        assert_eq!(message, FromServer::Paired);
        assert_eq!(stream, b"PRI * HTTP/2.0");
    }
}
