//! API client of `mu`, with the resume of the event stream.

mod client;
mod config;
mod device_id;
mod error;
mod events;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
mod limit;
mod presence;
mod sends;
mod surface;
mod telemetry;
pub mod transport;
mod world_id;

pub use client::{
    BackupStream, ConfigScope, EventStream, HashStream, PairingStream, PortalClient, SaveFrom,
    SettingsOf,
};
pub use config::{ConfigFollow, Failure, LayoutVersion, StoreHash};
pub use device_id::DeviceId;
pub use error::{ClientError, Code, Refusal, SaveError};
pub use events::{
    ClientEvent, InstanceId, JournalId, LostCause, Position, ResetCause, StreamsVersion, backoff,
};
pub use limit::{CALL_LIMIT, within};
pub use mu_proto::written_ulid;
pub use presence::{PresenceState, ReadPositions};
pub use sends::{Answered, Send, SendAnswer, SendId, Sends};
pub use surface::{
    OpenSurface, OpenedSurface, Surface, SurfaceAnswer, SurfaceId, SurfaceKey, SurfaceNews,
};
pub use telemetry::METRICS_TARGET;
pub use transport::{ApiStream, ApiTransport, NotAccepted, OpenError, UnixTransport};
pub use world_id::{NO_ID, NamedWorld, WorldId};
