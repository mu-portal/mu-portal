//! The id of a device.

use std::fmt;

use ulid::Ulid;

/// The id of a device: a ULID. The server makes it one time, and it never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeviceId(Ulid);

impl DeviceId {
    /// The id of `text`, or none for each text that is not the 26 upper-case characters that mu
    /// writes for a ULID.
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
