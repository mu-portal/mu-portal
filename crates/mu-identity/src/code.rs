//! The code of a pairing: six digits that a person compares on both sides.
//!
//! The code comes from the TLS connection and from a random number of each side. The server first
//! sends a hash of its number, and it shows the number after it has the one of the device. So
//! nobody between the two sides can try many connections until two codes are equal.

use std::fmt;
use std::io;

use rustls::{ConnectionCommon, Error};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_rustls::{client, server};

use crate::key::KeyError;
use crate::message::{self, FromDevice, FromServer};

/// The label of the bytes behind the code.
const LABEL: &[u8] = b"EXPORTER-mu-pairing-code";

/// The random number of one side. Its `Debug` does not show it.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nonce([u8; 32]);

impl Nonce {
    /// A new random number.
    ///
    /// # Errors
    ///
    /// [`KeyError::Generate`] if the library gives no random bytes.
    pub fn generate() -> Result<Self, KeyError> {
        let mut bytes = [0; 32];
        aws_lc_rs::rand::fill(&mut bytes).map_err(|_| KeyError::Generate)?;
        Ok(Self(bytes))
    }

    /// The hash that fixes the number before the other side knows it.
    #[must_use]
    pub fn commitment(&self) -> Commitment {
        Commitment(Sha256::digest(self.0).into())
    }
}

impl fmt::Debug for Nonce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Nonce")
    }
}

/// The hash of a [`Nonce`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commitment([u8; 32]);

/// The code of one pairing. Both sides compute it, and no message carries it. Its `Debug` does
/// not show it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Code([u8; 8]);

impl Code {
    fn of<Data>(
        connection: &ConnectionCommon<Data>,
        server: Nonce,
        device: Nonce,
    ) -> Result<Self, Error> {
        let context = [server.0, device.0].concat();
        connection
            .export_keying_material([0; 8], LABEL, Some(&context))
            .map(Self)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:06}", u64::from_be_bytes(self.0) % 1_000_000)
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code")
    }
}

/// The steps of the server to the code: its hash, the number of the device, its own number.
///
/// # Errors
///
/// The error of the stream, or [`io::ErrorKind::InvalidData`] for another message.
pub async fn agree_as_server<S>(stream: &mut server::TlsStream<S>) -> io::Result<Code>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let own = Nonce::generate().map_err(io::Error::other)?;
    let hash = own.commitment();
    message::write(stream, &FromServer::Commit { hash }).await?;
    let FromDevice::Nonce { nonce } = message::read(stream).await? else {
        return Err(out_of_order());
    };
    message::write(stream, &FromServer::Asking { nonce: own }).await?;
    Code::of(stream.get_ref().1, own, nonce).map_err(io::Error::other)
}

/// The steps of the device to the code, after the server sent `hash`.
///
/// # Errors
///
/// The error of the stream, or [`io::ErrorKind::InvalidData`] for another message or for a
/// number that does not have the hash.
pub async fn agree_as_device<S>(
    stream: &mut client::TlsStream<S>,
    hash: Commitment,
) -> io::Result<Code>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let own = Nonce::generate().map_err(io::Error::other)?;
    message::write(stream, &FromDevice::Nonce { nonce: own }).await?;
    let FromServer::Asking { nonce } = message::read(stream).await? else {
        return Err(out_of_order());
    };
    if nonce.commitment() != hash {
        let text = "the server changed its number for the code";
        return Err(io::Error::new(io::ErrorKind::InvalidData, text));
    }
    Code::of(stream.get_ref().1, nonce, own).map_err(io::Error::other)
}

fn out_of_order() -> io::Error {
    let text = "the other side sent a message that does not fit the step of the pairing";
    io::Error::new(io::ErrorKind::InvalidData, text)
}
