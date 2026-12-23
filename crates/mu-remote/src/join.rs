//! The device side of a pairing: from a link to the answer of the host.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use iroh::Endpoint;
use iroh::endpoint::{RecvStream, SendStream};
use mu_config::DeviceName;
use mu_identity::code::{Code, agree_as_device};
use mu_identity::endpoint::{self, ALPN, StartError};
use mu_identity::key::PrivateKey;
use mu_identity::link::Link;
use mu_identity::message::{self, FromDevice, FromServer, Refusal};
use mu_identity::tls::{self, DeviceStream, Mismatch, Protocol};
use thiserror::Error;
use tokio::io::Join;

/// The longest wait for the end of the connection.
const GOODBYE_MAX: Duration = Duration::from_secs(1);

/// Why a device did not join the server of a link.
#[derive(Debug, Error)]
pub enum JoinError {
    /// iroh does not start on this device.
    #[error(transparent)]
    Start(#[from] StartError),
    /// The library has no TLS 1.3.
    #[error(transparent)]
    Tls(#[from] rustls::Error),
    /// No server answered.
    #[error(
        "the server did not answer: the link can be too old or used, and mu pair on the host \
         makes a new one"
    )]
    NoServer,
    /// The server has no open pairing for the link.
    #[error(
        "the server did not take the link: it can be too old or used, and mu pair on the host \
         makes a new one"
    )]
    OldLink,
    /// Another key than the one of the link answered.
    #[error("the key of the server is not the key in the link: run mu pair again on the host")]
    OtherKey,
    /// The user of the host said no.
    #[error("the host refused this device")]
    Refused,
    /// The user of the host gave no answer in time.
    #[error(
        "nobody answered on the host in time, so this device is not paired: run mu pair again there"
    )]
    NoAnswer,
    /// `mu pair` ended before the answer.
    #[error(
        "mu pair ended on the host before the answer, so this device is not paired: run it again \
         there"
    )]
    Stopped,
    /// The server could not store the device.
    #[error("the server could not store this device: mu pair on the host shows the reason")]
    Store,
    /// The connection failed, or the server sent something else.
    #[error("the pairing failed: {0}")]
    Broken(#[from] io::Error),
}

impl From<Refusal> for JoinError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Token | Refusal::Busy => Self::OldLink,
            Refusal::Name => Self::Broken(io::Error::other("the server refused the device name")),
            Refusal::No => Self::Refused,
            Refusal::NoAnswer => Self::NoAnswer,
            Refusal::Stopped => Self::Stopped,
            Refusal::Store => Self::Store,
        }
    }
}

/// What the server says to the name of a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// Another paired device has the name, and the server waits for another one.
    InUse,
    /// The server took the name. Its user compares this code now.
    Code(Code),
}

/// A device that brought the token of a link. Call [`Joining::close`] at its end.
pub struct Joining {
    stream: DeviceStream<Join<RecvStream, SendStream>>,
    endpoint: Endpoint,
}

impl Joining {
    /// Connects to the server of `link` with `key`, and asks for `name`. It fails after `wait`
    /// with no answer.
    ///
    /// # Errors
    ///
    /// A [`JoinError`]. Nothing of it holds the link.
    pub async fn start(
        key: &PrivateKey,
        link: &Link,
        name: &DeviceName,
        wait: Duration,
    ) -> Result<(Self, Named), JoinError> {
        let config = tls::client_config(key, Protocol::Pairing, link.server)?;
        let endpoint = endpoint::dial(&link.reach).await?;
        let steps = async {
            let connection = endpoint
                .connect(link.reach.address(), ALPN)
                .await
                .map_err(|_| JoinError::NoServer)?;
            let (send, receive) = connection.open_bi().await.map_err(|_| JoinError::OldLink)?;
            let stream = tokio::io::join(receive, send);
            let mut stream = tls::connect(stream, Arc::new(config)).await.map_err(old)?;
            let first = FromDevice::Join {
                token: link.token.clone(),
                name: name.as_str().to_owned(),
            };
            message::write(&mut stream, &first).await.map_err(old)?;
            let answer = message::read(&mut stream).await.map_err(old)?;
            let named = named(&mut stream, answer).await?;
            Ok((stream, named))
        };
        match tokio::time::timeout(wait, steps).await {
            Ok(Ok((stream, named))) => Ok((Self { stream, endpoint }, named)),
            failed => {
                goodbye(&endpoint).await;
                Err(failed.map_or(JoinError::NoServer, |steps| {
                    steps.err().unwrap_or(JoinError::NoServer)
                }))
            }
        }
    }

    /// Asks for another name after [`Named::InUse`].
    ///
    /// # Errors
    ///
    /// A [`JoinError`].
    pub async fn rename(&mut self, name: &DeviceName) -> Result<Named, JoinError> {
        let name = name.as_str().to_owned();
        // The server drops the connection when the pairing ends during the question for a name.
        message::write(&mut self.stream, &FromDevice::Name { name })
            .await
            .map_err(old)?;
        let answer = message::read(&mut self.stream).await.map_err(old)?;
        named(&mut self.stream, answer).await
    }

    /// Waits until the user of the host answered and the server stored the device.
    ///
    /// # Errors
    ///
    /// A [`JoinError`], also for a no.
    pub async fn finish(&mut self) -> Result<(), JoinError> {
        match message::read(&mut self.stream).await? {
            FromServer::Paired => Ok(()),
            FromServer::Refused(refusal) => Err(refusal.into()),
            _ => Err(out_of_order()),
        }
    }

    /// Ends the connection, so that the server knows at once that the device is gone.
    pub async fn close(self) {
        goodbye(&self.endpoint).await;
    }
}

/// Closes `endpoint`. A server that is gone answers no goodbye, so the wait has a limit.
async fn goodbye(endpoint: &Endpoint) {
    let _ = tokio::time::timeout(GOODBYE_MAX, endpoint.close()).await;
}

/// The error of a connection that fails before the server took a name. An answer that this build
/// cannot read says nothing about the link.
fn old(error: io::Error) -> JoinError {
    match Mismatch::of(&error) {
        Some(Mismatch::OtherKey) => JoinError::OtherKey,
        None if is_unreadable(&error) => JoinError::Broken(error),
        Some(Mismatch::OwnKey) | None => JoinError::OldLink,
    }
}

/// Whether `error` is of a message and not of the TLS.
fn is_unreadable(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::InvalidData
        && error
            .get_ref()
            .is_some_and(|source| !source.is::<rustls::Error>())
}

/// The step after `answer`, which the server gave to a name.
async fn named(
    stream: &mut DeviceStream<Join<RecvStream, SendStream>>,
    answer: FromServer,
) -> Result<Named, JoinError> {
    match answer {
        FromServer::NameInUse => Ok(Named::InUse),
        FromServer::Commit { hash } => Ok(Named::Code(agree_as_device(stream, hash).await?)),
        FromServer::Refused(refusal) => Err(refusal.into()),
        FromServer::Asking { .. } | FromServer::Paired => Err(out_of_order()),
    }
}

fn out_of_order() -> JoinError {
    let text = "the server sent a message that does not fit the step of the pairing";
    JoinError::Broken(io::Error::new(io::ErrorKind::InvalidData, text))
}
