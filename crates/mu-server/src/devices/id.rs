//! The id of a device. The server makes it, and a rename keeps it.

use std::fmt;

use mu_core::Ulid;

/// The id of the host or of a paired device: a ULID. It is a type of its own, so no code can take
/// the id of a world for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceId(Ulid);

impl DeviceId {
    /// A new id, which no other device has.
    #[must_use]
    pub fn generate() -> Self {
        Self(Ulid::generate())
    }

    /// The id of `text`, or none for each text that is not the 26 upper-case characters that mu
    /// writes for an id.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        mu_proto::written_ulid(text).map(Self)
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
