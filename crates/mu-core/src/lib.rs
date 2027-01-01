//! Server engine for `mu`.
//!
//! The engine knows no wire format. `mu-server` adapts it to the API schema.

pub mod command;
pub mod connection;
pub mod error;
pub mod event;
pub mod framer;
mod hold;
mod ic;
pub mod import;
pub mod journal;
mod judge;
pub mod lua;
pub mod metadata;
pub mod player_names;
pub mod portal;
mod registry;
pub mod rules;
pub mod script;
pub mod secret;
mod session;
pub mod telnet;
pub mod tls;
pub mod transport;
mod who;
pub mod world;
pub mod world_ids;
pub mod world_name;

/// The target of the metric events of the engine and the API, which the layer of the metrics
/// reads.
pub const METRICS_TARGET: &str = "mu::metrics";

pub use command::{Command, Envelope, Origin};
pub use error::{LineBreakError, PortalError};
pub use event::{Event, EventKind, NewEvent, Seq, Source};
pub use framer::{
    Charset, Framer, Inbound, LineFramer, NewFramer, TelnetFramer, TelnetSettings, Tune,
};
pub use hold::{NoTurn, RestoreTurn};
pub use journal::{
    BadJournal, Chain, FileJournal, Fingerprint, Head, Journal, JournalError, LineKinds,
    MemoryJournal, Opened, Page, Restore, RestoreError, Restored, SearchPage, SearchRequest,
    SearchStart, StoredEvent, StreamError, StreamVersions, StreamsChange, Subscription,
    VersionsHold,
};
pub use judge::{MovedLine, StreamObserver};
pub use lua::LuaHost;
pub use metadata::{Metadata, MetadataError};
pub use player_names::{Found, NameFinder, NameSettings};
pub use portal::{Portal, Retired, WorldSetup};
pub use script::{
    DEPTH_LIMIT, Handler, Hook, HookAction, IDLE_LINE_BREAK_ERROR, IdleSend, LINE_BREAK_ERROR,
    LOG_KIND, LogLevel, Note, NoteKind, PlayerLine, PlayerSend, RATE_PER_SECOND, run_idle_hooks,
    run_player_hooks,
};
pub use secret::{
    BadPassword, BadSecretRef, EnvSecretStore, READ_LIMIT, Secret, SecretError, SecretRef,
    SecretSource, SecretStore, check_new_password, check_password, load_password,
};
pub use session::{SCRIPTS_APPLIED, SETTINGS_APPLIED, TokioClock, WorldState, WorldStatus};
pub use transport::{ByteStream, TcpTransport, Transport};
pub use ulid::Ulid;
pub use world::{
    AntiIdle, AntiIdleMode, Backoff, Changes, ImagesMode, Keepalive, KeepaliveMode, LineBreak,
    Login, MatchKib, Names, QuitPattern, Quote, Reconnect, ReconnectMode, ResolvedWorld,
    TlsSettings, WhoFields, WhoList,
};
pub use world_ids::{IdCell, Refreshed, WorldIds};
pub use world_name::{BadWorldName, WorldName};
