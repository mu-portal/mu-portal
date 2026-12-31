//! API server of `mu`: the adapter between the engine and the schema.

mod access;
mod backup;
pub mod control;
pub mod convert;
pub mod devices;
pub mod host;
pub mod images;
pub mod listener;
pub mod migrate;
mod presence;
pub mod secrets;
pub mod serve;
pub mod service;
#[cfg(feature = "slow-connect")]
mod slow_connect;
pub mod store;
#[cfg(test)]
mod test_api;
mod warnings;
mod watch;
pub mod write;

pub use access::Scope;
pub use control::{Control, Ending, Identity, Preflight};
pub use host::{Host, HostBuilder, HostError, Secrets, WorldRecipe};
pub use listener::{UnixSocket, lock_path};
pub use serve::{SERVING, ServeError, signals};
pub use service::PortalApi;
pub use store::Edited;
pub use store::{
    ClientConfig, ClientPart, ConflictKind, DEVICES_DIR, FileVersion, LAYOUTS_DIR, LayoutConflict,
    LayoutStep, NamedLayout, Notice, NoticeSink, Opened, RENAMES_MAX, Reloaded, SURFACES_DIR,
    SaveFrom, ServerCheck, SettingsId, SettingsOf, Store, WorldChange, WriteError, layout_path,
    settings_path,
};
